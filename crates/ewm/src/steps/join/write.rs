use std::{fs, io, os::unix::fs::symlink, path::Path};

use super::tree::{Node, Tree};

pub(super) fn write(tree: &Tree, root: &Path) -> Result<(), String> {
  fs::create_dir_all(root).map_err(|e| creating(&e, root))?;
  populate(tree, root)
}

fn populate(tree: &Tree, dir: &Path) -> Result<(), String> {
  tree.iter().try_for_each(|(name, node)| {
    let path = dir.join(name);
    match *node {
      #[expect(clippy::create_dir, reason = "parent is created before its children")]
      Node::Dir(ref sub) => fs::create_dir(&path)
        .map_err(|e| creating(&e, &path))
        .and_then(|()| populate(sub, &path)),
      Node::Leaf(ref leaf) =>
        symlink(&leaf.src, &path).map_err(|e| format!("linking {} to {}: {e}", path.display(), leaf.src.display())),
    }
  })
}

fn creating(e: &io::Error, path: &Path) -> String {
  format!("creating {}: {e}", path.display())
}
