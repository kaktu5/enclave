{
  lib,
  ewm,
}: let
  inherit (lib.attrsets) genAttrs;
  inherit (lib.lists) concatMap unique;
  inherit (lib.meta) getExe;

  toOutputs = p: genAttrs p.outputs (o: "${p.${o}}");
in
  {
    name ? package.name,
    package,
    extraPaths ? [],
    overridePaths ? [],
    passthru ? package.passthru or {},
    meta ? package.meta or {},
  }:
    derivation {
      inherit name;
      inherit (ewm) system;

      outputs =
        [package]
        ++ extraPaths ++ overridePaths
        |> concatMap (p: p.outputs)
        |> unique;

      builder = getExe ewm;
      args = ["join"];

      __structuredAttrs = true;
      manifest = {
        paths = [package] ++ extraPaths |> map toOutputs;
        overridePaths = overridePaths |> map toOutputs;
      };

      preferLocalBuild = true;
      allowSubstitutes = false;
    }
    // {inherit passthru meta;}
