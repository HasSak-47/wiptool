use std::{fmt::Display, path::PathBuf};

use anyhow::Result;
use clap::{Parser, ValueEnum};

use crate::{
    cli::Opts,
    formatted_text::{ANSIColor, FormattedString, FormattedText},
    table::TableGenerator,
};
use wiptool_core::{Location, Project, ProjectDir, ProjectStorage, Status};

#[derive(ValueEnum, Default, Clone, Debug)]
enum SortBy {
    #[default]
    Name,
    Completion,
    Category,
}

impl Display for SortBy{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", match self {
            Self::Name => "name",
            Self::Completion=> "completion",
            Self::Category=> "category",
        })
    }
}

/**
list all the projects
*/
#[derive(Parser, Clone)]
pub(crate) struct ProjectList {
    #[arg(short, long)]
    location: bool,

    #[arg(short, long)]
    state: bool,

    #[arg(long, default_value_t = SortBy::Name)]
    sort_by: SortBy,

    #[arg(long, value_delimiter = ',', default_value = "")]
    kinds: Vec<String>,

    #[arg(long)]
    status: Option<Status>,

    #[arg(long, conflicts_with = "status")]
    exact_status: Option<Status>,
}

impl ProjectList {
    fn generate_location_string(
        opts: &Opts,
        project: &Project,
        home_dir: &Option<PathBuf>,
    ) -> FormattedString {
        let loc_string = match &project.location {
            Some(Location::Local(project_location)) => {
                let display_location = if let Some(home) = &home_dir && opts.is_tty{
                    match project_location.strip_prefix(home) {
                        Ok(relative) => {
                            if relative.as_os_str().is_empty() {
                                String::from("~")
                            } else {
                                PathBuf::from("~").join(relative).display().to_string()
                            }
                        }
                        Err(_) => project_location.display().to_string(),
                    }
                } else {
                    project_location.display().to_string()
                };
                format!("{display_location}")
            }
            Some(Location::URL(project_location)) => {
                format!("{project_location}")
            }
            None => {
                format!("<unknown>")
            }
        };

        let a = FormattedString::new(loc_string);
        if opts.is_tty {
            a.color(ANSIColor::BLUE).bold()
        } else {
            a
        }
    }

    fn compare_todo(
        project_a: &(&ProjectDir, Project),
        project_b: &(&ProjectDir, Project),
    ) -> std::cmp::Ordering {
        return project_a
            .1
            .get_difficulty_completion()
            .total_cmp(&project_b.1.get_difficulty_completion());
    }

    fn compare_category(
        project_a: &(&ProjectDir, Project),
        project_b: &(&ProjectDir, Project),
    ) -> std::cmp::Ordering {
        let mut a = project_a.1.kinds.clone();
        a.sort();
        let mut b = project_b.1.kinds.clone();
        b.sort();

        return a.first().unwrap().cmp(b.first().unwrap());
    }

    fn compare_name(
        project_a: &(&ProjectDir, Project),
        project_b: &(&ProjectDir, Project),
    ) -> std::cmp::Ordering {
        let a = &project_a.1.name;
        let b = &project_b.1.name;

        return a.cmp(b);
    }

    pub fn run(&self, opts: &Opts, storage: &mut Box<dyn ProjectStorage>) -> Result<()> {
        let paths = storage.get_projects_path()?;
        let home_dir = dirs::home_dir();

        let mut projects: Vec<_> = paths
            .iter()
            .filter_map(|path| {
                log::debug!("getting path: {path:?}",);
                let project = storage.get_project(path.to_owned().to_owned()).ok()?;
                let project_status = &project
                    .milestones
                    .get(&project.current_milestone)
                    .unwrap()
                    .status;

                if let Some(s) = &self.exact_status {
                    if *s != *project_status {
                        return None;
                    }
                }

                if let Some(s) = &self.status {
                    if !project_status.aproximate(s) {
                        return None;
                    }
                }

                return Some((path, project));
            })
            .collect();

            match self.sort_by{
                SortBy::Name => projects.sort_by(ProjectList::compare_name),
                SortBy::Completion => projects.sort_by(ProjectList::compare_todo),
                SortBy::Category => projects.sort_by(ProjectList::compare_category),
            }

        let mut col_names = vec!["project"];
        if self.state {
            col_names.extend(&["completion", "dif", "todo dif"]);
        }

        let mut formats = TableGenerator::new(col_names);

        for (path, project) in projects {
            let mut prefix = FormattedText::new();
            prefix.push_str(path.to_string());

            if self.location {
                prefix.push_str("@");
                prefix.push_fmtstr(ProjectList::generate_location_string(
                    &opts, &project, &home_dir,
                ));
            }

            let done = project.get_done_difficulty();
            let todo = project.get_todo_difficulty();
            let comp = if done + todo != 0. {
                todo / (done + todo)
            } else {
                1.
            };

            let mut e = vec![prefix];
            if self.state {
                e.extend([
                    format!("{comp:5.1}%").into(),
                    format!("{:.2}", done + todo).into(),
                    format!("{todo:.2}").into(),
                ]);
            }
            formats.add_entry(e);
        }

        if self.state {
            formats.format_as_table()
        } else {
            formats.format_as_list()
        }
        .iter()
        .for_each(|a| println!("{a}"));

        Ok(())
    }
}
