{
  inputs.nixpkgs.url = "https://channels.nixos.org/nixos-unstable/nixexprs.tar.zst";

  outputs = {
    self,
    nixpkgs,
  }: let
    sources = import ./lon.nix;

    inherit (nixpkgs) lib;
    inherit (lib.attrsets) mapAttrs zipAttrsWith;
    inherit (lib.lists) foldl';

    mapSystems = systems: f:
      systems
      |> map (s: f s |> mapAttrs (_: v: {${s} = v;}))
      |> zipAttrsWith (_: foldl' (a: b: a // b) {});
  in
    mapSystems ["aarch64-darwin" "aarch64-linux" "x86_64-linux"] (system: let
      pkgs = nixpkgs.legacyPackages.${system};
      inherit ((import sources.fenix {inherit pkgs;}).latest) rustfmt;

      formatterInputs = [rustfmt pkgs.alejandra pkgs.prettier pkgs.tombi];
    in {
      devShells.default = pkgs.mkShell {
        inputsFrom = [self.legacyPackages.${system}.ewm];
        packages =
          formatterInputs
          ++ [
            # nix
            pkgs.lon
            pkgs.nixd

            # rust
            pkgs.clippy
            pkgs.rust-analyzer
          ];
      };

      formatter = pkgs.writeShellApplication {
        name = "nix3-fmt-wrapper";
        runtimeInputs = [pkgs.fd] ++ formatterInputs;
        text = ''
          fd "$@" -t f -e md -e yml -X prettier --write --log-level warn
          fd "$@" -t f -e nix -E lon.nix -X alejandra --quiet
          fd "$@" -t f -e rs -X rustfmt
          fd "$@" -t f -e toml -X tombi format --quiet
        '';
      };

      legacyPackages = import ./pkgs {inherit lib pkgs;};
    });
}
