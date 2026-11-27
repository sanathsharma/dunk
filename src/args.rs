use clap::{Arg, ArgAction, ArgMatches, Command};
use serde::Deserialize;
use std::env;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Layout {
  Unified,
  Split,
}

/// The corners of the pane borders.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Border {
  #[default]
  Plain,
  Rounded,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Scope {
  /// Staged, unstaged and untracked changes together.
  #[default]
  All,
  Staged,
  Unstaged,
}

#[derive(Debug)]
pub struct Args {
  pub directory: Option<PathBuf>,
  pub revisions: Vec<String>,
  /// The single commit whose own changes to show.
  pub commit: Option<String>,
  pub paths: Vec<String>,
  pub scope: Scope,
  pub layout: Option<Layout>,
  pub border: Option<Border>,
  pub theme: Option<String>,
  pub context: Option<u32>,
  pub watch: Option<bool>,
  pub syntax: Option<bool>,
  pub config: Option<PathBuf>,
}

fn command() -> Command {
  display_args(selection_args(Command::new("dunk")))
}

/// The options that choose which changes to show.
fn selection_args(cmd: Command) -> Command {
  cmd
    .version(env!("CARGO_PKG_VERSION"))
    .about("Terminal viewer for git diffs")
    .arg(
      Arg::new("revisions")
        .help("Revision or range to diff, e.g. HEAD~3 or main..feature")
        .value_name("REV")
        .num_args(0..=2),
    )
    .arg(
      Arg::new("paths")
        .help("Limit the diff to these pathspecs")
        .value_name("PATH")
        .last(true)
        .num_args(0..),
    )
    .arg(
      Arg::new("directory")
        .short('C')
        .long("directory")
        .help("Run as if started in this directory")
        .value_name("PATH"),
    )
    .arg(
      Arg::new("staged")
        .long("staged")
        .help("Show only staged changes")
        .action(ArgAction::SetTrue)
        .conflicts_with_all(["unstaged", "revisions"]),
    )
    .arg(
      Arg::new("unstaged")
        .long("unstaged")
        .help("Show only unstaged changes")
        .action(ArgAction::SetTrue)
        .conflicts_with("revisions"),
    )
    .arg(
      Arg::new("commit")
        .long("commit")
        .help("Show the changes made by one commit")
        .value_name("REV")
        .conflicts_with_all(["staged", "unstaged", "revisions"]),
    )
}

/// The options that shape what is drawn and when it refreshes.
fn display_args(cmd: Command) -> Command {
  cmd
    .arg(
      Arg::new("layout")
        .long("layout")
        .help("How to lay out the diff")
        .value_name("LAYOUT")
        .value_parser(["unified", "split"]),
    )
    .arg(
      Arg::new("border")
        .long("border")
        .help("Corner style of the pane borders")
        .value_name("STYLE")
        .value_parser(["plain", "rounded"]),
    )
    .arg(
      Arg::new("theme")
        .long("theme")
        .help("Syntax highlighting theme")
        .value_name("NAME")
        .value_parser(crate::highlight::resolve_theme),
    )
    .arg(
      Arg::new("context")
        .short('U')
        .long("context")
        .help("Number of context lines around each change")
        .value_name("N")
        .value_parser(clap::value_parser!(u32)),
    )
    .arg(
      Arg::new("watch")
        .short('w')
        .long("watch")
        .help("Refresh when files change")
        .action(ArgAction::SetTrue)
        .overrides_with("no-watch"),
    )
    .arg(
      Arg::new("no-watch")
        .long("no-watch")
        .help("Do not refresh when files change, even if the config file asks for it")
        .action(ArgAction::SetTrue)
        .overrides_with("watch"),
    )
    .arg(
      Arg::new("syntax")
        .long("syntax")
        .help("Enable syntax highlighting, even if the config file turns it off")
        .action(ArgAction::SetTrue)
        .overrides_with("no-syntax"),
    )
    .arg(
      Arg::new("no-syntax")
        .long("no-syntax")
        .help("Disable syntax highlighting")
        .action(ArgAction::SetTrue)
        .overrides_with("syntax"),
    )
    .arg(
      Arg::new("config")
        .long("config")
        .help("Read settings from this file instead of the default config file")
        .value_name("PATH"),
    )
}

fn from_matches(m: &ArgMatches) -> Args {
  let scope = if m.get_flag("staged") {
    Scope::Staged
  } else if m.get_flag("unstaged") {
    Scope::Unstaged
  } else {
    Scope::All
  };
  let layout = m.get_one::<String>("layout").map(|l| {
    if l == "split" {
      Layout::Split
    } else {
      Layout::Unified
    }
  });
  let border = m.get_one::<String>("border").map(|b| {
    if b == "rounded" {
      Border::Rounded
    } else {
      Border::Plain
    }
  });
  // The later of a flag and its opposite wins, and neither means unset.
  let toggle = |on: &str, off: &str| {
    if m.get_flag(off) {
      Some(false)
    } else if m.get_flag(on) {
      Some(true)
    } else {
      None
    }
  };
  let many = |id: &str| {
    m.get_many::<String>(id)
      .map(|v| v.cloned().collect())
      .unwrap_or_default()
  };

  Args {
    directory: m.get_one::<String>("directory").map(PathBuf::from),
    revisions: many("revisions"),
    commit: m.get_one::<String>("commit").cloned(),
    paths: many("paths"),
    scope,
    layout,
    border,
    theme: m.get_one::<String>("theme").cloned(),
    context: m.get_one::<u32>("context").copied(),
    watch: toggle("watch", "no-watch"),
    syntax: toggle("syntax", "no-syntax"),
    config: m.get_one::<String>("config").map(PathBuf::from),
  }
}

pub fn parse() -> Args {
  from_matches(&command().get_matches())
}

#[cfg(test)]
impl Args {
  pub fn parse_from(args: &[&str]) -> Self {
    from_matches(&command().get_matches_from(args))
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  fn parse_from(args: &[&str]) -> Args {
    from_matches(&command().get_matches_from(args))
  }

  #[test]
  fn defaults() {
    let a = parse_from(&["dunk"]);
    assert_eq!(a.scope, Scope::All);
    assert_eq!(a.layout, None);
    assert_eq!(a.border, None);
    assert!(a.watch.is_none() && a.syntax.is_none() && a.config.is_none());
    assert!(a.revisions.is_empty() && a.paths.is_empty());
  }

  #[test]
  fn revisions_and_paths() {
    let a = parse_from(&["dunk", "main", "feature", "--", "src/", "*.rs"]);
    assert_eq!(a.revisions, ["main", "feature"]);
    assert_eq!(a.paths, ["src/", "*.rs"]);
  }

  #[test]
  fn staged_conflicts_with_revision() {
    assert!(
      command()
        .try_get_matches_from(["dunk", "--staged", "HEAD"])
        .is_err()
    );
  }

  #[test]
  fn commit_takes_one_value_and_allows_paths() {
    let a = parse_from(&["dunk", "--commit", "HEAD~2", "--", "src/"]);
    assert_eq!(a.commit.as_deref(), Some("HEAD~2"));
    assert!(a.revisions.is_empty());
    assert_eq!(a.paths, ["src/"]);
  }

  #[test]
  fn commit_needs_a_value_and_conflicts_with_other_selections() {
    for argv in [
      &["dunk", "--commit"][..],
      &["dunk", "--commit", "HEAD", "--staged"],
      &["dunk", "--commit", "HEAD", "--unstaged"],
      &["dunk", "--commit", "HEAD", "main"],
      &["dunk", "main", "--commit", "HEAD"],
    ] {
      assert!(command().try_get_matches_from(argv).is_err(), "{argv:?}");
    }
  }

  #[test]
  fn theme_is_validated_and_canonicalized() {
    assert_eq!(
      parse_from(&["dunk", "--theme", "nord"]).theme.as_deref(),
      Some("Nord")
    );
    let err = command()
      .try_get_matches_from(["dunk", "--theme", "nope"])
      .unwrap_err()
      .to_string();
    assert!(err.contains("unknown theme 'nope'"), "{err}");
  }

  #[test]
  fn the_last_of_a_flag_and_its_opposite_wins() {
    assert_eq!(parse_from(&["dunk", "-w", "--no-watch"]).watch, Some(false));
    assert_eq!(parse_from(&["dunk", "--no-watch", "-w"]).watch, Some(true));
    assert_eq!(
      parse_from(&["dunk", "--no-syntax", "--syntax"]).syntax,
      Some(true)
    );
  }

  #[test]
  fn border_takes_plain_or_rounded() {
    assert_eq!(
      parse_from(&["dunk", "--border", "rounded"]).border,
      Some(Border::Rounded)
    );
    assert_eq!(
      parse_from(&["dunk", "--border", "plain"]).border,
      Some(Border::Plain)
    );
    assert!(
      command()
        .try_get_matches_from(["dunk", "--border", "double"])
        .is_err()
    );
  }

  #[test]
  fn flags() {
    let a = parse_from(&["dunk", "-w", "--layout", "split", "-U", "5", "--no-syntax"]);
    assert_eq!(a.watch, Some(true));
    assert_eq!(a.syntax, Some(false));
    assert_eq!(a.layout, Some(Layout::Split));
    assert_eq!(a.context, Some(5));
  }
}
