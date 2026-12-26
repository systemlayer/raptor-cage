mod cli;
mod config;
mod inhibitor;
mod invoker;
mod list;
mod sandbox;
mod subprocess;
mod system;

use clap::Parser;
use cli::{Cli, Commands};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
  let args = Cli::parse();
  match args.command {
    Commands::Run(options) => invoker::run(options).await,
    Commands::List { category } => list::list(category),
    Commands::Wait {
      process_names,
      program,
      args,
    } => subprocess::run(process_names, program, args),
  }
}
