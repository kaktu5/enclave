{
  lib,
  ewm,
}: let
  inherit (lib.attrsets) filterAttrs optionalAttrs;
  inherit (lib.meta) getExe;

  toFile = f': let
    f = filterAttrs (_: v: v != null) f';
  in
    f
    // {
      kind =
        if f ? source
        then "link"
        else "text";
    }
    // optionalAttrs (f ? source) {source = "${f.source}";};
in
  name: files:
    derivation {
      inherit name;
      inherit (ewm) system;

      builder = getExe ewm;
      args = ["write"];

      __structuredAttrs = true;
      manifest = files |> map toFile;

      preferLocalBuild = true;
      allowSubstitutes = false;
    }
