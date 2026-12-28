mod completion;

pub mod milestones;
pub mod projects;
pub mod tasks;

use std::{
    env::current_dir,
    fs::File,
    path::PathBuf,
    sync::{Arc, Mutex},
};

use anyhow::{Result, bail};
use clap::{Args, Parser, Subcommand};

use crate::cli::{milestones::MilestoneCommands, projects::ProjectCommands, tasks::TaskCommands};
use wiptool_core::{
    Location, ProjectDir, ProjectStorage,
    storage::{ReadResolver, WriteResolver},
};

use self::completion::Completion;

#[derive(Parser, Clone)]
#[command(name="wiptool", version, about, long_about = None)]
struct Cli {
    #[command(flatten)]
    opts: Opts,

    #[command(subcommand)]
    command: Commands,
}

#[allow(dead_code)]
fn data_dir() -> PathBuf {
    let mut d = dirs::data_dir().unwrap();
    d.push("wiptool");

    d
}

fn is_tty() -> bool {
    use libc::{STDOUT_FILENO, isatty};
    return unsafe { isatty(STDOUT_FILENO) == 1 };
}

#[derive(Args, Debug, Default, Clone)]
pub(crate) struct Opts {
    #[arg(long, default_value_t = false)]
    debug: bool,

    #[arg(short, long)]
    verbose: bool,

    #[arg(short, long, default_value_t = is_tty() )]
    is_tty: bool,

    #[arg(short, long, default_value_os_t = data_dir())]
    pub(crate) db_path: PathBuf,
}

#[derive(Subcommand, Clone)]
enum Commands {
    #[command(subcommand)]
    Task(TaskCommands),

    #[command(subcommand)]
    Project(ProjectCommands),

    #[command(subcommand)]
    Milestone(MilestoneCommands),

    Completion(Completion),
}

struct Loader {}

impl WriteResolver for Loader {
    fn get_writer(
        &mut self,
        loc: &dyn AsRef<Location>,
    ) -> std::io::Result<Box<dyn std::io::Write>> {
        return Ok(Box::new(match loc.as_ref() {
            Location::Local(path) => File::create(path)?,
            _ => todo!(),
        }));
    }
}

impl ReadResolver for Loader {
    fn get_read(&mut self, loc: &dyn AsRef<Location>) -> std::io::Result<Box<dyn std::io::Read>> {
        return Ok(Box::new(match loc.as_ref() {
            Location::Local(path) => File::open(path)?,
            _ => todo!(),
        }));
    }
}

pub fn run() -> Result<()> {
    let cli = Cli::parse();
    let mut opts = cli.opts;

    if opts.debug {
        ::log::set_max_level(log::LevelFilter::Debug);
        log::debug!("running on debug by opts");
    } else if opts.verbose {
        ::log::set_max_level(log::LevelFilter::Info);
        log::debug!("running on info by opts");
    } else {
        ::log::set_max_level(log::LevelFilter::Warn);
        log::debug!("running on warn by opts");
    }
    log::debug!("running on debug mode");

    if let Commands::Completion(completion) = &cli.command {
        completion.run();
        return Ok(());
    }

    if let Err(e) = std::fs::create_dir(&opts.db_path) {
        match e.kind() {
            std::io::ErrorKind::AlreadyExists => {}
            a => bail!("Project Manager Data Error {a:?}"),
        }
    }

    opts.db_path.push("projects");
    opts.db_path.set_extension("toml");
    if !std::fs::exists(&opts.db_path)? {
        let _ = File::create(&opts.db_path);
    }

    let cluster = wiptool_dbs::StatusCluster::load(
        Arc::new(Mutex::new(Loader {})),
        Some(Arc::new(Mutex::new(Loader {}))),
        &opts.db_path,
    )?;
    log::debug!("storage: {cluster:?}");
    let mut storage: Box<dyn ProjectStorage> = Box::new(cluster);

    match cli.command {
        Commands::Milestone(milestone) => milestone.run(&opts, &mut storage)?,
        Commands::Task(task) => task.run(&opts, &mut storage)?,
        Commands::Project(project) => project.run(&opts, &mut storage)?,
        Commands::Completion(_) => unreachable!("completion exits before storage initialization"),
    }

    Ok(())
}

// get project path use project at cwd if none are found
pub fn get_project_path(
    project: &Option<String>,
    storage: &mut Box<dyn ProjectStorage>,
) -> anyhow::Result<ProjectDir> {
    return Ok(if let Some(project) = project {
        // shitty ass ser/de lmao
        ProjectDir::parse(project.clone() + if project.ends_with("/") { "" } else { "/" })?
    } else {
        let cwd = current_dir()?;
        let p = storage.find_project_at_location(Location::Local(cwd.clone()));
        if let Err(_) = p {
            bail!("there is no project in cwd: {}", cwd.display());
        }
        p.unwrap()
    });
}
