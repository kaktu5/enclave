use std::path::PathBuf;

use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub enum RuntimeEnv {
  Set {
    name: String,
    value: String,
  },
  SetDefault {
    name: String,
    value: String,
  },
  Prepend {
    name: String,
    value: String,
    separator: Option<char>,
  },
  Append {
    name: String,
    value: String,
    separator: Option<char>,
  },
  Unset {
    name: String,
  },
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub enum Flag {
  Set { name: String, value: Option<String> },
  SetDefault { name: String, value: Option<String> },
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Ewm {
  pub exe_path: PathBuf,
  pub argv0: Option<String>,
  pub working_directory: Option<PathBuf>,
  pub runtime_env: Vec<RuntimeEnv>,
  pub arg_separator: Option<char>,
  pub prepend_args: Vec<Flag>,
  pub append_args: Vec<Flag>,
}
