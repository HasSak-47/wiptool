use crate::formatted_text::FormattedText;

#[derive(Debug)]
struct Entry {
    v: Vec<FormattedText>,
}

#[derive(Debug)]
struct Header {
    name: FormattedText,
    width: usize,
}

#[derive(Debug)]
pub struct TableGenerator {
    entries: Vec<Entry>,
    headers: Vec<Header>,
}

impl TableGenerator {
    pub fn new<I: IntoIterator<Item = impl Into<FormattedText>>>(headers: I) -> Self {
        let mut generator = Self {
            entries: Vec::new(),
            headers: Vec::new(),
        };
        generator.headers = headers
            .into_iter()
            .map(|f| Header {
                width: 0,
                name: f.into(),
            })
            .collect();

        return generator;
    }

    pub fn add_entry(&mut self, v: Vec<FormattedText>) {
        self.headers
            .iter_mut()
            .zip(v.iter().map(|a| a.len()))
            .for_each(|(a, b)| {
                a.width = b.max(a.width);
            });
        self.entries.push(Entry { v });
    }

    pub fn format_as_table(mut self) -> Vec<String> {
        self.headers.iter_mut().for_each(|a| {
            a.width = a.width.max(a.name.len());
        });
        let ansi_width = self.headers[0].name.ansi_len();
        let non_ansi_width = self.headers[0].name.len();
        let width = self.headers[0].width + (ansi_width - non_ansi_width);

        let mut v: Vec<_> = vec![self.headers.iter().skip(1).fold(
            format!("{:^width$}", self.headers[0].name.to_string()),
            |mut a, header| {
                let ansi_width = header.name.ansi_len();
                let non_ansi_width = header.name.len();
                let width = header.width + (ansi_width - non_ansi_width);
                a += &format!(" | {:^width$}", header.name.to_string());
                a
            },
        )];
        v.append(
            &mut self
                .entries
                .into_iter()
                .map(|entry| {
                    let ansi_width = entry.v[0].ansi_len();
                    let non_ansi_width = entry.v[0].len();
                    let width = self.headers[0].width + (ansi_width - non_ansi_width);
                    let mut root = format!("{:<width$}", entry.v[0].to_string());

                    for (h, i) in self.headers.iter().skip(1).zip(entry.v.iter().skip(1)) {
                        root += &format!(" | {:>width$}", i.to_string(), width = h.width,);
                    }

                    root
                })
                .collect(),
        );
        v
    }

    pub fn format_as_list(self) -> Vec<String> {
        let single_col = self.headers.len() == 1;
        self.entries
            .into_iter()
            .map(|entry| {
                let ansi_width = entry.v[0].ansi_len();
                let non_ansi_width = entry.v[0].len();
                let width = if !single_col {
                    self.headers[0].width + (ansi_width - non_ansi_width)
                } else {
                    0
                };
                let mut root = format!("{:<width$}", entry.v[0].to_string());

                for (h, i) in self.headers.iter().skip(1).zip(entry.v.iter().skip(1)) {
                    root += &format!(
                        " | {}: {:>width$}",
                        h.name.to_string(),
                        i.to_string(),
                        width = if !single_col { h.width } else { 0 },
                    );
                }

                root
            })
            .collect()
    }
}
