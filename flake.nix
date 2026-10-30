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
    inherit (lib.meta) getExe;

    mapSystems = systems: f:
      systems
      |> map (s: f s |> mapAttrs (_: v: {${s} = v;}))
      |> zipAttrsWith (_: foldl' (a: b: a // b) {});
  in
    mapSystems ["aarch64-darwin" "aarch64-linux" "x86_64-linux"] (system: let
      pkgs = nixpkgs.legacyPackages.${system};
      rustfmt = (import sources.fenix {inherit pkgs;}).latest.rustfmt;
    in {
      apps.lon = {
        type = "app";
        program = getExe pkgs.lon;
      };

      devShells.default = import ./internal/devshell.nix {inherit lib pkgs rustfmt self;};

      formatter = import ./internal/formatter.nix {inherit lib pkgs rustfmt;};

      legacyPackages = import ./pkgs {inherit lib pkgs;};
    });
}
