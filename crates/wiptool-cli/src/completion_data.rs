use crate::formatted_text::FormattedText;

#[derive(Debug)]
struct CompletionState {
    prefix: FormattedText,
    done: f64,
    todo: f64,
    estimate: Option<u64>,
}

#[derive(Debug)]
pub struct CompletionFormatGenerator {
    states: Vec<CompletionState>,
    max_overall: usize,
    max_todo: usize,
    max_prefix: usize,
}

impl CompletionState {
    pub fn generate_state_string(
        self,
        overall_width: usize,
        todo_width: usize,
    ) -> (FormattedText, FormattedText) {
        let overall = self.done + self.todo;
        let completion = if overall == 0. {
            1.
        } else {
            self.done / overall
        };

        let mut postfix = FormattedText::new();
        postfix.push_str(format!(
            " | completion: {:>5.1}% | dif: {overall:>overall_width$.2} | todo dif: {:>todo_width$.2}",
            completion * 100.,
            self.todo
        ));

        if let Some(estimate) = self.estimate {
            postfix.push_str(format!(" | estimate: {estimate} min"));
        }

        return (self.prefix, postfix);
    }
}

impl CompletionFormatGenerator {
    pub fn new() -> Self {
        return Self {
            states: Vec::new(),
            max_todo: 0,
            max_overall: 0,
            max_prefix: 0,
        };
    }

    pub fn add_state(
        &mut self,
        prefix: FormattedText,
        todo: f64,
        done: f64,
        estimate: Option<u64>,
    ) {
        let overall = done + todo;
        let overall_width = format!("{overall:.2}").len();
        let todo_width = format!("{todo:.2}").len();
        let prefix_width = prefix.ansi_len();

        if self.max_overall < overall_width {
            self.max_overall = overall_width;
        }
        if self.max_todo < todo_width {
            self.max_todo = todo_width;
        }

        if self.max_prefix < prefix_width {
            self.max_prefix = prefix_width;
        }

        self.states.push(CompletionState {
            prefix,
            done,
            todo,
            estimate,
        });
    }

    pub fn format(self) -> Vec<String> {
        self.states
            .into_iter()
            .map(|comp| {
                let (prefix, postfix) = comp.generate_state_string(self.max_overall, self.max_todo);

                format!(
                    "{:prec$} | {}",
                    prefix.to_string(),
                    postfix.to_string(),
                    prec = self.max_prefix,
                )
            })
            .collect()
    }
}
