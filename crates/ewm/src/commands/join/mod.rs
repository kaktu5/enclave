mod tree;
mod write;

use std::{collections::BTreeSet, iter, path::Path};

use serde::Deserialize;

use self::{
  tree::{Conflict, Tree, merge, scan},
  write::write,
};
use crate::attrs::{Attrs, Outputs};

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Manifest {
  paths: Vec<Outputs>,
  override_paths: Vec<Outputs>,
}

impl Manifest {
  fn provided(&self) -> impl Iterator<Item = &str> {
    self
      .paths
      .iter()
      .chain(&self.override_paths)
      .flat_map(|outputs| outputs.keys().map(String::as_str))
  }

  fn sources<'a>(&'a self, name: &'a str) -> impl Iterator<Item = (&'a Path, bool)> + 'a {
    let paths = self.paths.iter().map(|outputs| (outputs, false));
    let override_paths = self.override_paths.iter().map(|outputs| (outputs, true));
    paths
      .chain(override_paths)
      .filter_map(move |(outputs, overrides)| outputs.get(name).map(|src| (src.as_path(), overrides)))
  }
}

struct Merged<'a> {
  name: &'a str,
  dst: &'a Path,
  tree: Tree,
  conflicts: Vec<Conflict>,
}

pub fn run(attrs: &Attrs<Manifest>) -> Result<(), String> {
  let names: BTreeSet<&str> = attrs
    .outputs
    .keys()
    .map(String::as_str)
    .chain(attrs.manifest.provided())
    .collect();

  let merged = names
    .into_iter()
    .map(|name| join_output(attrs, name))
    .collect::<Result<Vec<Merged>, String>>()?;

  let conflicts: Vec<(&str, &Conflict)> = merged
    .iter()
    .flat_map(|m| m.conflicts.iter().map(move |c| (m.name, c)))
    .collect();

  if conflicts.is_empty() {
    merged.iter().try_for_each(|m| write(&m.tree, m.dst))
  } else {
    Err(report(&conflicts))
  }
}

fn join_output<'a>(attrs: &'a Attrs<Manifest>, name: &'a str) -> Result<Merged<'a>, String> {
  let dst = attrs.output(name)?;

  let (tree, conflicts) = attrs
    .manifest
    .sources(name)
    .try_fold(
      (Tree::new(), Vec::new()),
      |(mut tree, mut conflicts), (src, overrides)| {
        conflicts.extend(merge(&mut tree, scan(src)?, overrides));
        Ok::<_, String>((tree, conflicts))
      },
    )
    .map_err(|e| format!("output `{name}`: {e}"))?;

  Ok(Merged {
    name,
    dst,
    tree,
    conflicts,
  })
}

fn report(conflicts: &[(&str, &Conflict)]) -> String {
  let n = conflicts.len();
  let plural = if n == 1 { "" } else { "s" };
  iter::once(format!("{n} conflict{plural} while joining:"))
    .chain(
      conflicts
        .iter()
        .map(|&(output, conflict)| format!("  output `{output}`: {conflict}")),
    )
    .collect::<Vec<_>>()
    .join("\n")
}
