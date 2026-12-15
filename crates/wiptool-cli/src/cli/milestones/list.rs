use anyhow::Result;
use clap::Parser;

use crate::{
    cli::{get_project_path, Opts},
    table::TableGenerator,
};
use wiptool_core::{Milestone, ProjectStorage};

/**
lists milestones for a project
*/
#[derive(Parser, Clone)]
pub(crate) struct ListMilestones {
    project: Option<String>,
}

impl ListMilestones {
    fn completion(milestone: &Milestone) -> f64 {
        let done = milestone
            .tasks
            .values()
            .filter(|task| !task.todo)
            .fold(0., |total, task| total + task.difficulty.unwrap_or(0.));
        let todo = milestone
            .tasks
            .values()
            .filter(|task| task.todo)
            .fold(0., |total, task| total + task.difficulty.unwrap_or(0.));
        let total = done + todo;

        if total == 0. {
            1.
        } else {
            done / total
        }
    }

    pub fn run(&self, _: &Opts, storage: &mut Box<dyn ProjectStorage>) -> Result<()> {
        let path = get_project_path(&self.project, storage)?;
        let project = storage.get_project(path.clone())?;
        let current = project.current_milestone;

        let mut table = TableGenerator::new(["milestone", "status", "completion"]);

        for (name, milestone) in storage.get_milestones(path)? {
            let marker = if name == current { "*" } else { " " };
            table.add_entry(vec![
                format!("{marker} @{name}").into(),
                milestone.status.to_string().into(),
                format!("{:.1}%", Self::completion(&milestone) * 100.).into(),
            ]);
        }

        table
            .format_as_list()
            .iter()
            .for_each(|line| println!("{line}"));

        Ok(())
    }
}
