mod cli;
mod completion_data;
mod formatted_text;
mod inner_log;

use anyhow::Result;

fn main() -> Result<()> {
    inner_log::init_log();
    cli::run()
}
