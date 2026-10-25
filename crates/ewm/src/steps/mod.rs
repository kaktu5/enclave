pub mod join;
pub mod write;

use std::fs;

use serde::Deserialize;

use crate::attrs::{Attrs, Outputs};

pub trait Step {
  fn run(&self, outputs: &Outputs) -> Result<(), String>;
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
  join: Option<join::Manifest>,
  write: Option<write::Manifest>,
}

pub fn run(attrs: &Attrs<Manifest>) -> Result<(), String> {
  let (outputs, manifest) = (&attrs.outputs, &attrs.manifest);

  for path in outputs.paths() {
    fs::create_dir_all(path).map_err(|e| format!("failed to create `{}`: {e}", path.display()))?;
  }

  if let Some(ref m) = manifest.join {
    m.run(outputs)?;
  }
  if let Some(ref m) = manifest.write {
    m.run(outputs)?;
  }

  Ok(())
}
