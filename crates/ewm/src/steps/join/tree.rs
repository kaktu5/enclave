use std::{
  collections::BTreeMap,
  ffi::{OsStr, OsString},
  fmt, fs, io,
  path::{Path, PathBuf},
};

pub(super) type Tree = BTreeMap<OsString, Node>;

pub(super) enum Node {
  Dir(Tree),
  Leaf(Leaf),
}

#[derive(Clone)]
pub(super) struct Leaf {
  pub src: PathBuf,
  pub is_symlink: bool,
}

impl fmt::Display for Leaf {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    let kind = if self.is_symlink { "symlink" } else { "file" };
    write!(f, "{kind} `{}`", self.src.display())
  }
}

pub(super) enum Conflict {
  Collision { at: PathBuf, earlier: Leaf, later: Leaf },
  DirThenLeaf { at: PathBuf, later: Leaf },
  LeafThenDir { at: PathBuf, earlier: Leaf },
}

impl fmt::Display for Conflict {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    match *self {
      Self::Collision {
        ref at,
        ref earlier,
        ref later,
      } => write!(f, "`{}` is provided twice: {earlier} and {later}", at.display()),
      Self::DirThenLeaf { ref at, ref later } => write!(f, "`{}` is both a directory and a {later}", at.display()),
      Self::LeafThenDir { ref at, ref earlier } => write!(f, "`{}` is both a {earlier} and a directory", at.display()),
    }
  }
}

pub(super) fn scan(dir: &Path) -> Result<Tree, String> {
  let reading = |e: io::Error| format!("reading {}: {e}", dir.display());

  let mut tree = Tree::new();
  for result in fs::read_dir(dir).map_err(reading)? {
    let entry = result.map_err(reading)?;
    let path = entry.path();
    let file_type = entry
      .file_type()
      .map_err(|e| format!("reading file type for {}: {e}", path.display()))?;

    let node = if file_type.is_dir() {
      Node::Dir(scan(&path)?)
    } else {
      Node::Leaf(Leaf {
        src: path,
        is_symlink: file_type.is_symlink(),
      })
    };
    tree.insert(entry.file_name(), node);
  }

  Ok(tree)
}

pub(super) fn merge(base: &mut Tree, extra: Tree, overrides: bool) -> Vec<Conflict> {
  union(base, extra, overrides, Path::new(""))
}

fn union(base: &mut Tree, extra: Tree, overrides: bool, at: &Path) -> Vec<Conflict> {
  if base.is_empty() {
    *base = extra;
    return Vec::new();
  }

  extra
    .into_iter()
    .flat_map(|(name, node)| {
      if let Some(old) = base.get_mut(&name) {
        combine(old, node, overrides, at, &name)
      } else {
        base.insert(name, node);
        Vec::new()
      }
    })
    .collect()
}

fn combine(old: &mut Node, new: Node, overrides: bool, at: &Path, name: &OsStr) -> Vec<Conflict> {
  let here = || at.join(name);

  match (old, new) {
    (&mut Node::Dir(ref mut earlier), Node::Dir(later)) => union(earlier, later, overrides, &here()),
    (&mut Node::Leaf(ref mut earlier), Node::Leaf(later)) if overrides || earlier.src == later.src => {
      *earlier = later;
      Vec::new()
    },
    (&mut Node::Leaf(ref earlier), Node::Leaf(later)) => vec![Conflict::Collision {
      at: here(),
      earlier: earlier.clone(),
      later,
    }],
    (&mut Node::Dir(_), Node::Leaf(later)) => vec![Conflict::DirThenLeaf { at: here(), later }],
    (&mut Node::Leaf(ref earlier), Node::Dir(_)) => vec![Conflict::LeafThenDir {
      at: here(),
      earlier: earlier.clone(),
    }],
  }
}
