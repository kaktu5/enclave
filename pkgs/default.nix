{
  lib,
  pkgs,
}: let
  inherit (lib.attrsets) filterAttrs mapAttrs';
  inherit (lib.customisation) callPackageWith;
  inherit (lib.filesystem) readDir;
  inherit (lib.fixedPoints) fix;
  inherit (lib.strings) removeSuffix;
in
  fix (final: let
    callPackage = callPackageWith (pkgs // final);
  in
    readDir ./.
    |> filterAttrs (name: _: name != "default.nix")
    |> mapAttrs' (name: _: {
      name = name |> removeSuffix ".nix";
      value = callPackage ./${name} {};
    }))
