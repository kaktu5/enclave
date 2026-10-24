mod attrs;
mod commands;

use std::{
  env,
  path::{Path, PathBuf},
  process::ExitCode,
};

use commands::{join, write};

const EWMI_EXE: Option<&str> = option_env!("EWMI_EXE");

macro_rules! dispatch {
  ($args:expr; $($name:literal => $run:path),+ $(,)?) => {
    match *$args.as_slice() {
      $([ref cmd] if cmd == $name => $crate::attrs::load_then($run),)+
      [] => Err(String::from("missing subcommand")),
      [ref cmd] => Err(format!("unknown subcommand: `{cmd}`")),
      [..] => Err(String::from("too many arguments")),
    }
  };
}

#[expect(clippy::print_stderr, reason = "the only place that reports errors")]
fn main() -> ExitCode {
  let _ewm_path = EWMI_EXE.map_or_else(
    || Path::new(env!("CARGO_MANIFEST_DIR")).join("target/debug/ewmi"),
    PathBuf::from,
  );

  let args: Vec<String> = env::args().skip(1).collect();
  dispatch!(
    args;
    "join" => join::run,
    "write" => write::run
  )
  .inspect_err(|e| eprintln!("error: {e}"))
  .map_or(ExitCode::FAILURE, |()| ExitCode::SUCCESS)
}
