# wiptool-wasm

This crate is the JavaScript/WASM binding for wiptool's Rust
`ProjectStorage`. It exports `ProjectStorage` and `JsResolver`.

The resolver backend is any JavaScript object with these methods:

```js
read(path)              // returns Uint8Array, or undefined when missing
write(path, bytes)      // receives a Uint8Array
```

Example:

```js
import init, { JsResolver, ProjectStorage } from "wiptool-wasm";

await init();
const files = new Map();
const resolver = new JsResolver({
  read: path => files.get(path),
  write: (path, bytes) => files.set(path, new Uint8Array(bytes)),
});

const storage = new ProjectStorage("projects.toml", resolver, resolver);
const projects = storage.get_projects_path();
```

`set_read_resolver` and `set_write_resolver` can replace either resolver
after construction. Rust writes are committed through the backend's `write`
method when `commit_changes()` is called. Storage paths use wiptool's normal
syntax, such as `project/`, `project/@milestone/`, or `project/@milestone/task`;
statuses use strings such as `in-progress.active`.
