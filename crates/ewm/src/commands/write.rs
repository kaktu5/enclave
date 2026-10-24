use std::{
  fs::{self, OpenOptions},
  io::Write as _,
  os::unix::fs::{OpenOptionsExt as _, symlink},
  path::{Component, Path, PathBuf},
};

use serde::Deserialize;

use crate::attrs::Attrs;

type Manifest = Vec<File>;

#[derive(Deserialize)]
#[serde(deny_unknown_fields, tag = "kind", rename_all = "camelCase")]
pub enum File {
  Text {
    target: PathBuf,
    text: String,
    #[serde(default)]
    executable: bool,
  },
  Link {
    target: PathBuf,
    source: PathBuf,
  },
}

impl File {
  fn target(&self) -> Result<&Path, String> {
    let (Self::Text { ref target, .. } | Self::Link { ref target, .. }) = *self;

    target
      .components()
      .all(|c| matches!(c, Component::Normal(_)))
      .then_some(target.as_path())
      .ok_or_else(|| {
        format!(
          "`{}`: target must be a relative path without `.` or `..`",
          target.display()
        )
      })
  }
}

pub fn run(attrs: &Attrs<Manifest>) -> Result<(), String> {
  let out = attrs.output("out")?;

  attrs.manifest.iter().try_for_each(|file| create(out, file))
}

fn create(out: &Path, file: &File) -> Result<(), String> {
  let path = out.join(file.target()?);

  if let Some(dir) = path.parent() {
    fs::create_dir_all(dir).map_err(|e| format!("failed to create `{}`: {e}", dir.display()))?;
  }

  match *file {
    File::Text {
      ref text,
      ref executable,
      ..
    } => {
      let mode = if *executable { 0o555 } else { 0o444 };

      OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(mode)
        .open(&path)
        .and_then(|mut f| f.write_all(text.as_bytes()))
        .map_err(|e| format!("failed to write `{}`: {e}", path.display()))
    },

    File::Link { ref source, .. } =>
      symlink(source, &path).map_err(|e| format!("failed to link `{}` -> `{}`: {e}", path.display(), source.display())),
  }
}
