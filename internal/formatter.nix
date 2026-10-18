{
  lib,
  pkgs,
  rustfmt,
}: let
  inherit (lib.attrsets) attrValues;
  inherit (pkgs) writeShellApplication;
in
  writeShellApplication {
    name = "enclave-nix3-fmt-wrapper";

    runtimeInputs = attrValues {
      inherit rustfmt;
      inherit (pkgs) alejandra fd prettier taplo;
    };

    runtimeEnv.RUST_LOG = "warn";

    text = ''
      fd "$@" -t f -e json -e md -e yml -E npins/sources.json -X prettier --write --log-level warn
      fd "$@" -t f -e nix -E npins/default.nix -X alejandra --quiet
      fd "$@" -t f -e rs -X rustfmt
      fd "$@" -t f -e toml -X taplo format
    '';
  }
