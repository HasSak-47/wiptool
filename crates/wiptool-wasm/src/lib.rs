use std::{
    io::{self, Cursor, Read, Write},
    str::FromStr,
    sync::{Arc, Mutex},
};

use js_sys::{Function, Reflect, Uint8Array};
use wasm_bindgen::prelude::*;
use wiptool_core::{
    Location, Project, ProjectDir, ProjectStorage as CoreProjectStorage, Status,
    storage::{ReadResolver, WriteResolver},
};
use wiptool_dbs::StatusCluster;

#[wasm_bindgen]
pub struct JsResolver {
    backend: js_sys::Object,
}

impl Clone for JsResolver {
    fn clone(&self) -> Self {
        Self {
            backend: self.backend.clone(),
        }
    }
}

#[wasm_bindgen]
impl JsResolver {
    #[wasm_bindgen(constructor)]
    pub fn new(backend: JsValue) -> Result<JsResolver, JsValue> {
        if !backend.is_object() {
            return Err(JsValue::from_str("resolver backend must be an object"));
        }
        let object: js_sys::Object = backend.into();
        for name in ["read", "write"] {
            let value = Reflect::get(&object, &JsValue::from_str(name))?;
            if !value.is_function() {
                return Err(JsValue::from_str(&format!(
                    "resolver backend must provide a {name} method"
                )));
            }
        }
        Ok(Self { backend: object })
    }
}

fn location_key(location: &dyn AsRef<Location>) -> String {
    match location.as_ref() {
        Location::Local(path) => path.to_string_lossy().into_owned(),
        Location::URL(url) => url.clone(),
    }
}

fn js_error(error: JsValue) -> io::Error {
    io::Error::other(
        error
            .as_string()
            .unwrap_or_else(|| "JavaScript resolver error".into()),
    )
}

fn method(backend: &js_sys::Object, name: &str) -> io::Result<Function> {
    Reflect::get(backend, &JsValue::from_str(name))
        .map_err(js_error)?
        .dyn_into::<Function>()
        .map_err(|_| io::Error::other(format!("resolver method is not callable: {name}")))
}

impl WriteResolver for JsResolver {
    fn get_writer(&mut self, loc: &dyn AsRef<Location>) -> io::Result<Box<dyn Write>> {
        Ok(Box::new(JsWriter {
            backend: self.backend.clone(),
            path: location_key(loc),
            bytes: Vec::new(),
        }))
    }
}

impl ReadResolver for JsResolver {
    fn get_read(&mut self, loc: &dyn AsRef<Location>) -> io::Result<Box<dyn Read>> {
        let path = location_key(loc);
        let read = method(&self.backend, "read")?;
        let value = read
            .call1(&self.backend, &JsValue::from_str(&path))
            .map_err(js_error)?;
        if value.is_undefined() || value.is_null() {
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                format!("resolver file not found: {path}"),
            ));
        }
        Ok(Box::new(Cursor::new(Uint8Array::new(&value).to_vec())))
    }
}

struct JsWriter {
    backend: js_sys::Object,
    path: String,
    bytes: Vec<u8>,
}

impl Write for JsWriter {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.bytes.extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl Drop for JsWriter {
    fn drop(&mut self) {
        let Ok(write) = method(&self.backend, "write") else {
            return;
        };
        let bytes = Uint8Array::from(self.bytes.as_slice());
        let _ = write.call2(&self.backend, &JsValue::from_str(&self.path), &bytes);
    }
}

fn to_js<T: serde::Serialize>(value: &T) -> Result<JsValue, JsValue> {
    let json =
        serde_json::to_string(value).map_err(|error| JsValue::from_str(&error.to_string()))?;
    js_sys::JSON::parse(&json).map_err(|error| JsValue::from_str(&format!("{error:?}")))
}

fn from_js<T: serde::de::DeserializeOwned>(value: JsValue) -> Result<T, JsValue> {
    let json = js_sys::JSON::stringify(&value)
        .map_err(|error| JsValue::from_str(&format!("{error:?}")))?
        .as_string()
        .ok_or_else(|| JsValue::from_str("could not stringify JavaScript value"))?;
    serde_json::from_str(&json).map_err(|error| JsValue::from_str(&error.to_string()))
}

fn rust_error(error: anyhow::Error) -> JsValue {
    JsValue::from_str(&error.to_string())
}

fn path(value: &str) -> Result<ProjectDir, JsValue> {
    ProjectDir::try_from(value).map_err(rust_error)
}

#[wasm_bindgen(js_name = ProjectStorage)]
pub struct ProjectStorageBinding {
    storage: StatusCluster,
}

#[wasm_bindgen(js_class = ProjectStorage)]
impl ProjectStorageBinding {
    #[wasm_bindgen(constructor)]
    pub fn new(
        database_location: String,
        read_resolver: JsResolver,
        write_resolver: Option<JsResolver>,
    ) -> Result<ProjectStorageBinding, JsValue> {
        let reader: Arc<Mutex<dyn ReadResolver>> = Arc::new(Mutex::new(read_resolver));
        let writer: Option<Arc<Mutex<dyn WriteResolver>>> = write_resolver
            .map(|resolver| Arc::new(Mutex::new(resolver)) as Arc<Mutex<dyn WriteResolver>>);
        let storage =
            StatusCluster::load(reader, writer, Location::Local(database_location.into()))
                .map_err(rust_error)?;
        Ok(Self { storage })
    }

    pub fn set_read_resolver(&mut self, resolver: JsResolver) -> Result<(), JsValue> {
        self.storage
            .set_read_resolver(Arc::new(Mutex::new(resolver)))
            .map_err(rust_error)
    }

    pub fn set_write_resolver(&mut self, resolver: Option<JsResolver>) -> Result<(), JsValue> {
        match resolver {
            Some(resolver) => self
                .storage
                .set_write_resolver(Arc::new(Mutex::new(resolver)))
                .map_err(rust_error),
            None => Err(JsValue::from_str("a write resolver is required")),
        }
    }

    pub fn get_projects_path(&mut self) -> Result<JsValue, JsValue> {
        let paths = self.storage.get_projects_path().map_err(rust_error)?;
        to_js(&paths.iter().map(ToString::to_string).collect::<Vec<_>>())
    }

    pub fn get_project(&mut self, project_path: String) -> Result<JsValue, JsValue> {
        to_js(
            &self
                .storage
                .get_project(path(&project_path)?)
                .map_err(rust_error)?,
        )
    }

    pub fn get_task(&mut self, task_path: String) -> Result<JsValue, JsValue> {
        to_js(
            &self
                .storage
                .get_task(path(&task_path)?)
                .map_err(rust_error)?,
        )
    }

    pub fn get_milestones(&mut self, project_path: String) -> Result<JsValue, JsValue> {
        to_js(
            &self
                .storage
                .get_milestones(path(&project_path)?)
                .map_err(rust_error)?,
        )
    }

    pub fn task_exists(&mut self, task_path: String) -> Result<bool, JsValue> {
        self.storage
            .task_exists(path(&task_path)?)
            .map_err(rust_error)
    }

    pub fn project_exists(&mut self, project_path: String) -> Result<bool, JsValue> {
        self.storage
            .project_exists(path(&project_path)?)
            .map_err(rust_error)
    }

    pub fn rename_project(
        &mut self,
        project_path: String,
        new_name: String,
    ) -> Result<(), JsValue> {
        self.storage
            .rename_project(path(&project_path)?, new_name)
            .map_err(rust_error)
    }

    pub fn rename_milestone(
        &mut self,
        project_path: String,
        new_name: String,
    ) -> Result<(), JsValue> {
        self.storage
            .rename_milestone(path(&project_path)?, new_name)
            .map_err(rust_error)
    }

    pub fn rename_task(&mut self, task_path: String, new_name: String) -> Result<(), JsValue> {
        self.storage
            .rename_task(path(&task_path)?, new_name)
            .map_err(rust_error)
    }

    pub fn set_current_milestone(
        &mut self,
        project_path: String,
        milestone: String,
    ) -> Result<(), JsValue> {
        self.storage
            .set_current_milestone(path(&project_path)?, milestone)
            .map_err(rust_error)
    }

    pub fn set_status(&mut self, project_path: String, status: String) -> Result<(), JsValue> {
        let status = Status::from_str(&status).map_err(|error| JsValue::from_str(&error))?;
        self.storage
            .set_status(path(&project_path)?, status)
            .map_err(rust_error)
    }

    pub fn create_project(
        &mut self,
        project_path: String,
        project: JsValue,
        storage_location: JsValue,
    ) -> Result<(), JsValue> {
        self.storage
            .create_project(
                path(&project_path)?,
                from_js::<Project>(project)?,
                from_js::<Location>(storage_location)?,
            )
            .map_err(rust_error)
    }

    pub fn create_milestone(
        &mut self,
        project_path: String,
        milestone: JsValue,
    ) -> Result<(), JsValue> {
        self.storage
            .create_milestone(path(&project_path)?, from_js(milestone)?)
            .map_err(rust_error)
    }

    pub fn create_task(&mut self, task_path: String, task: JsValue) -> Result<(), JsValue> {
        self.storage
            .create_task(path(&task_path)?, from_js(task)?)
            .map_err(rust_error)
    }

    pub fn delete_task(&mut self, task_path: String) -> Result<(), JsValue> {
        self.storage
            .delete_task(path(&task_path)?)
            .map_err(rust_error)
    }

    pub fn delete_project(&mut self, project_path: String) -> Result<(), JsValue> {
        self.storage
            .delete_project(path(&project_path)?)
            .map_err(rust_error)
    }

    pub fn promote_task(&mut self, task_path: String) -> Result<(), JsValue> {
        self.storage
            .promote_task(path(&task_path)?)
            .map_err(rust_error)
    }

    pub fn commit_changes(&mut self) -> Result<(), JsValue> {
        self.storage.commit_changes().map_err(rust_error)
    }
}
