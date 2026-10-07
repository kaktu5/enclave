use std::{
  collections::BTreeMap,
  fs,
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

pub fn load<M: DeserializeOwned>(path: &Path) -> Result<Attrs<M>, String> {
  fs::read(path)
    .map_err(|e| format!("reading {}: {e}", path.display()))
    .and_then(|bytes| serde_json::from_slice(&bytes).map_err(|e| format!("parsing {}: {e}", path.display())))
}
