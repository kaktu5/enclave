{
  lib,
  ewm,
  stdenvNoCC,
}: let
  inherit (lib.attrsets) genAttrs;
  inherit (lib.lists) concatMap unique;
  inherit (lib.meta) getExe;
  inherit (stdenvNoCC) mkDerivation;
in
  {
    name ? package.name,
    package,
    extraPaths ? [],
    overlays ? [],
    passthru ? {},
    meta ? {},
  }: let
    toOutputs = p: genAttrs p.outputs (o: "${p.${o}}");
  in
    mkDerivation {
      inherit name passthru meta;
      outputs =
        [package]
        ++ extraPaths ++ overlays
        |> concatMap (p: p.outputs)
        |> unique;

      __structuredAttrs = true;
      manifest = {
        inputs = [package] ++ extraPaths |> map toOutputs;
        overlays = overlays |> map toOutputs;
      };

      preferLocalBuild = true;
      allowSubstitutes = false;

      buildCommand = "${getExe ewm} join \"$NIX_ATTRS_JSON_FILE\"";
    }
