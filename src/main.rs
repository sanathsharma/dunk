mod app;
mod args;
mod chord;
mod config;
mod diff;
mod editor;
mod highlight;
mod jobs;
mod palette;
mod restore;
mod split;
mod staging;
mod ui;
mod vcs;
mod watch;
mod words;
mod worker;

use config::{Config, Settings};
use std::error::Error;
use std::io::{self, IsTerminal};
use std::path::Path;
use std::process::ExitCode;
use vcs::{Commit, DiffRequest, Git};

fn run() -> Result<(), Box<dyn Error>> {
  let args = args::parse();
  let config = Config::load(args.config.as_deref())?;
  let settings = Settings::resolve(&args, config);
  if !io::stdout().is_terminal() {
    return Err("dunk needs a terminal".into());
  }
  let dir = args.directory.as_deref().unwrap_or_else(|| Path::new("."));
  let git = Git::new(dir);
  let root = git.root()?;
  // Looked up once, so the header and the diff stay on the same commit even
  // if the ref moves while dunk is open.
  let commit = args.commit.map(|rev| git.commit(&rev)).transpose()?;
  let request = DiffRequest {
    scope: args.scope,
    revisions: commit.as_ref().map_or(args.revisions, Commit::revisions),
    paths: args.paths,
    context: settings.context,
  };

  let mut terminal = ratatui::try_init()?;
  let result = app::run(&mut terminal, git, &request, commit, settings, &root);
  ratatui::try_restore()?;
  Ok(result?)
}

fn main() -> ExitCode {
  match run() {
    Ok(()) => ExitCode::SUCCESS,
    Err(e) => {
      eprintln!("dunk: {e}");
      ExitCode::FAILURE
    }
  }
}
