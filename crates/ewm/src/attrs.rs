use std::{
  collections::BTreeMap,
  env, fs,
  path::{Path, PathBuf},
};

use serde::{Deserialize, de::DeserializeOwned};

pub type Outputs = BTreeMap<String, PathBuf>;

#[derive(Deserialize)]
pub struct Attrs<M> {
  pub outputs: Outputs,
  pub manifest: M,
}

impl<M> Attrs<M> {
  pub fn output(&self, name: &str) -> Result<&Path, String> {
    self
      .outputs
      .get(name)
      .map(PathBuf::as_path)
      .ok_or_else(|| format!("derivation has no output `{name}`"))
  }
}

pub fn load_then<M, F, T>(f: F) -> Result<T, String>
where
  M: DeserializeOwned,
  F: FnOnce(&Attrs<M>) -> Result<T, String>,
{
  let path = env::var_os("NIX_ATTRS_JSON_FILE")
    .map(PathBuf::from)
    .ok_or_else(|| String::from("NIX_ATTRS_JSON_FILE environment variable not set"))?;

  fs::read(&path)
    .map_err(|e| format!("reading {}: {e}", path.display()))
    .and_then(|bytes| serde_json::from_slice(&bytes).map_err(|e| format!("parsing {}: {e}", path.display())))
    .and_then(|attrs| f(&attrs))
}
