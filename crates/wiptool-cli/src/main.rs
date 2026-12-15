mod cli;
mod formatted_text;
mod inner_log;
mod table;
mod tui;

use anyhow::Result;

fn main() -> Result<()> {
    inner_log::init_log();
    cli::run()
}
