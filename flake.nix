{
  inputs.nixpkgs.url = "https://channels.nixos.org/nixos-unstable/nixexprs.tar.zst";

  outputs = {
    self,
    nixpkgs,
  }: let
    # Dev-only inputs, lazily fetched and kept out of consumers' flake.lock.
    dev = import ./lon.nix;

    inherit (nixpkgs) lib;
    inherit (lib.attrsets) mapAttrs mergeAttrsList zipAttrsWith;

    mapSystems = systems: f:
      systems
      |> map (s: f s |> mapAttrs (_: v: {${s} = v;}))
      |> zipAttrsWith (_: mergeAttrsList);
  in
    mapSystems ["aarch64-darwin" "aarch64-linux" "x86_64-linux"] (system: let
      pkgs = nixpkgs.legacyPackages.${system};
      fenix = (import dev.fenix {inherit pkgs system;}).latest;

      formatterInputs = [pkgs.alejandra pkgs.rumdl pkgs.tombi fenix.rustfmt];
    in {
      devShells.default = pkgs.mkShell {
        inputsFrom = [self.legacyPackages.${system}.ewm];
        packages =
          [
            pkgs.lon
            pkgs.nixd

            pkgs.clippy
            pkgs.rust-analyzer
          ]
          ++ formatterInputs;
      };

      formatter = pkgs.writeShellApplication {
        name = "nix3-fmt-wrapper";
        runtimeInputs = [pkgs.fd] ++ formatterInputs;
        text = ''
          fd -t f -e md -X rumdl fmt --quiet
          fd -t f -e nix -E lon.nix -X alejandra --quiet
          fd -t f -e rs -X rustfmt
          fd -t f -e toml -X tombi format --quiet
        '';
      };

      legacyPackages = import ./pkgs {inherit lib pkgs;};
    });
}
