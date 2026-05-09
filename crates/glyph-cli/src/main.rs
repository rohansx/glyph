use anyhow::Result;
use clap::{Parser, Subcommand};
use std::path::PathBuf;

mod commands;
mod config;

#[derive(Parser)]
#[command(name = "glyph", version, about = "render markdown to polished html")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// render a markdown file to html
    Render {
        /// path to .md file
        input: PathBuf,
        /// optional output path (defaults to <input>.html)
        #[arg(short, long)]
        output: Option<PathBuf>,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Command::Render { input, output } => commands::render::run(input, output),
    }
}
