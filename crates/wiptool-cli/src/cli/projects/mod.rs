use clap::Subcommand;

pub mod delete;
pub mod init;
pub mod list;
pub mod new;
pub mod rename;
pub mod set;

use delete::*;
use init::*;
use list::*;
use new::*;
use rename::*;

use crate::cli::Opts;
use wiptool_core::ProjectStorage;

#[derive(Subcommand, Clone)]
pub(crate) enum ProjectCommands {
    /// Stop tracking a project.
    Delete(DeleteProject),
    /// Track a project from an existing status file.
    Init(InitProject),
    /// List tracked projects.
    List(ProjectList),
    /// Create and track a new project.
    New(NewProject),
    /// Rename a tracked project.
    Rename(RenameProject),
}

impl ProjectCommands {
    pub fn run(&self, opts: &Opts, storage: &mut Box<dyn ProjectStorage>) -> anyhow::Result<()> {
        match self {
            ProjectCommands::Init(cmd) => cmd.run(opts, storage)?,
            ProjectCommands::New(cmd) => cmd.run(opts, storage)?,
            ProjectCommands::List(cmd) => cmd.run(opts, storage)?,
            ProjectCommands::Delete(cmd) => cmd.run(opts, storage)?,
            ProjectCommands::Rename(cmd) => cmd.run(opts, storage)?,
        }
        return Ok(());
    }
}
