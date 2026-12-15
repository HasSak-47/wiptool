pub mod add;
pub mod edit;
pub mod list;
pub mod mark;
pub mod promote;
pub mod remove;
pub mod rename;

use add::*;
use edit::*;
use list::*;
use mark::*;
use promote::*;
use remove::*;
use rename::*;

use crate::cli::Opts;
use clap::Subcommand;
use wiptool_core::ProjectStorage;

#[derive(Subcommand, Clone)]
pub(crate) enum TaskCommands {
    /// Add a task to a project milestone.
    Add(AddTask),
    /// List tasks in a project milestone.
    List(ListTasks),
    /// Mark a task as pending or done.
    Mark(MarkTask),
    /// Promote a task into a project.
    Promote(PromoteTask),
    /// Rename a task while preserving its data.
    Rename(RenameTask),
    /// Delete a task from a project milestone.
    Delete(DeleteTask),
    /// Edit a task's optional metadata.
    Edit(EditTask),
}

impl TaskCommands {
    pub fn run(&self, opts: &Opts, storage: &mut Box<dyn ProjectStorage>) -> anyhow::Result<()> {
        match self {
            TaskCommands::Add(cmd) => cmd.run(opts, storage)?,
            TaskCommands::Mark(cmd) => cmd.run(opts, storage)?,
            TaskCommands::List(cmd) => cmd.run(opts, storage)?,
            TaskCommands::Promote(cmd) => cmd.run(opts, storage)?,
            TaskCommands::Delete(cmd) => cmd.run(opts, storage)?,
            TaskCommands::Rename(cmd) => cmd.run(opts, storage)?,
            TaskCommands::Edit(cmd) => cmd.run(opts, storage)?,
        }
        return Ok(());
    }
}
