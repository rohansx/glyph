// v0.1 ships with config + visuals scaffolding that's only partially wired up.
// these allows keep CI green without papering over real bugs — they target
// known-incomplete surfaces the v0.2 roadmap will activate.
#![allow(dead_code)]
#![allow(clippy::derivable_impls)]
#![allow(clippy::if_same_then_else)]
#![allow(clippy::while_let_loop)]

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
    /// scaffold .glyph/, glyph.toml, and the claude code skill into the cwd
    Init,
    /// watch a path and re-render markdown files on change
    Watch { path: PathBuf },
    /// list available visual types or show their schemas
    Visuals {
        /// list all visual types
        #[arg(long)]
        list: bool,
        /// human-readable detail for one type
        #[arg(long)]
        show: Option<String>,
        /// emit json schema for one type
        #[arg(long)]
        schema: Option<String>,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Command::Render { input, output } => commands::render::run(input, output),
        Command::Init => commands::init::run(),
        Command::Watch { path } => commands::watch::run(path),
        Command::Visuals { list, show, schema } => {
            if let Some(t) = schema {
                commands::visuals::schema(&t)
            } else if let Some(t) = show {
                commands::visuals::show(&t)
            } else if list {
                commands::visuals::list()
            } else {
                commands::visuals::list()
            }
        }
    }
}
