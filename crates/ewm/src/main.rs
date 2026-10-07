mod attrs;
mod commands;

use std::{
  path::{Path, PathBuf},
  process::ExitCode,
};

use commands::join;
use pound::Parse;

const EWMI_EXE: Option<&str> = option_env!("EWMI_EXE");

#[derive(Parse)]
enum Args {
  Join { attrs: PathBuf },
}

fn main() -> ExitCode {
  let _ewm_path = Path::new(EWMI_EXE.unwrap_or("target/debug/ewmi"));

  #[expect(clippy::print_stderr, reason = "only place that prints")]
  match Args::parse() {
    Args::Join { attrs } => attrs::load(&attrs).and_then(|a| join::run(&a)),
  }
  .inspect_err(|e| eprintln!("error: {e}"))
  .map_or(ExitCode::FAILURE, |()| ExitCode::SUCCESS)
}
