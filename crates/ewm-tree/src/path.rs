use std::{
  fmt,
  path::{Component, Path, PathBuf},
};

use serde::Deserialize;

#[expect(clippy::module_name_repetitions, reason = "`Rel` alone would be unclear")]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(try_from = "PathBuf")]
pub struct RelPath(PathBuf);

impl TryFrom<PathBuf> for RelPath {
  type Error = String;

  #[inline]
  fn try_from(path: PathBuf) -> Result<Self, String> {
    let normalized: Option<PathBuf> = path
      .components()
      .map(|c| match c {
        Component::Normal(part) => Some(part),
        Component::Prefix(_) | Component::RootDir | Component::CurDir | Component::ParentDir => None,
      })
      .collect();

    match normalized {
      Some(p) if !p.as_os_str().is_empty() => Ok(Self(p)),
      _ => Err(format!(
        "invalid path `{}`: must be relative, normalized and non-empty",
        path.display()
      )),
    }
  }
}

impl AsRef<Path> for RelPath {
  #[inline]
  fn as_ref(&self) -> &Path {
    &self.0
  }
}

impl fmt::Display for RelPath {
  #[inline]
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    fmt::Display::fmt(&self.0.display(), f)
  }
}

#[cfg(test)]
mod test {
  use std::path::PathBuf;

  use super::RelPath;

  fn p(s: &str) -> Result<String, String> {
    RelPath::try_from(PathBuf::from(s)).map(|p| p.to_string())
  }

  #[test]
  fn normalizes() {
    for (input, expected) in [
      ("a/b", "a/b"),
      ("a//b", "a/b"),
      ("a/./b", "a/b"),
      ("a/b/", "a/b"),
      ("a/b/.", "a/b"),
    ] {
      assert_eq!(p(input).as_deref(), Ok(expected), "(input: `{input}`)");
    }
  }

  #[test]
  fn rejects() {
    for input in ["", ".", "..", "./a", "../a", "a/..", "a/../b", "/", "/a"] {
      assert!(p(input).is_err(), "`{input}` should be rejected");
    }
  }
}
