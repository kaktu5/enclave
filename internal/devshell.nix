{
  lib,
  pkgs,
  rustfmt,
  self,
}: let
  inherit (lib.attrsets) attrValues;
  inherit (pkgs) mkShell;
  inherit (pkgs.stdenv.hostPlatform) system;
  inherit (self.legacyPackages.${system}) ewm;
in
  mkShell {
    name = "enclave-devshell";

    inputsFrom = [ewm];

    packages = attrValues {
      # nix
      inherit (pkgs) alejandra nixd npins;

      # rust
      inherit rustfmt;
      inherit (pkgs) clippy rust-analyzer;

      # toml
      inherit (pkgs) taplo;
    };
  }
