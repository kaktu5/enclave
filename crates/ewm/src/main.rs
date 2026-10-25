mod attrs;
mod steps;

use std::process::ExitCode;

fn main() -> ExitCode {
  #[expect(clippy::print_stderr, reason = "the only place that reports errors")]
  if let Err(e) = attrs::load_then(steps::run) {
    eprintln!("error: {e}");
    return ExitCode::FAILURE;
  }

  ExitCode::SUCCESS
}
