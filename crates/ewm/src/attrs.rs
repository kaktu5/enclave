use std::{
  collections::BTreeMap,
  env, fs,
  path::{Path, PathBuf},
};

use serde::{Deserialize, de::DeserializeOwned};

#[derive(Deserialize)]
#[serde(transparent)]
pub struct Outputs(BTreeMap<String, PathBuf>);

impl Outputs {
  pub fn path(&self, name: &str) -> Result<&Path, String> {
    self
      .0
      .get(name)
      .map(PathBuf::as_path)
      .ok_or_else(|| format!("no output `{name}`"))
  }

  pub fn iter(&self) -> impl Iterator<Item = (&str, &Path)> {
    self.0.iter().map(|(name, path)| (name.as_str(), path.as_path()))
  }

  pub fn names(&self) -> impl Iterator<Item = &str> {
    self.0.keys().map(String::as_str)
  }

  pub fn paths(&self) -> impl Iterator<Item = &Path> {
    self.0.values().map(PathBuf::as_path)
  }
}

#[derive(Deserialize)]
pub struct Attrs<M> {
  pub outputs: Outputs,
  pub manifest: M,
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
