{
  lib,
  pkgs,
}: let
  inherit (lib.attrsets) optionalAttrs;
  inherit (lib.fileset) toSource unions;
  inherit (lib.licenses) eupl12;
  inherit (lib.lists) optionals;
  inherit (lib.trivial) importTOML;
  inherit (pkgs) clang wild;
  inherit (pkgs.rustPlatform) buildRustPackage;
  inherit (pkgs.stdenv.hostPlatform) isAarch64 isLinux isx86_64;

  rootPath = ../.;

  workspaceCargoToml = (importTOML /${rootPath}/Cargo.toml).workspace;

  hasWild = isLinux && (isx86_64 || isAarch64);
in
  {
    pname,
    env ? {},
    stripAllList ? [],
  }: let
    cargoToml = importTOML /${rootPath}/crates/${pname}/Cargo.toml;
  in
    buildRustPackage (finalAttrs: {
      inherit pname;
      inherit (workspaceCargoToml.package) version;

      src = toSource {
        root = rootPath;
        fileset = unions [
          /${rootPath}/Cargo.lock
          /${rootPath}/Cargo.toml
          /${rootPath}/crates
        ];
      };
      cargoLock.lockFile = finalAttrs.src + /Cargo.lock;

      nativeBuildInputs = optionals hasWild [clang wild];
      env = env // optionalAttrs hasWild {RUSTFLAGS = "-Clinker=clang -Clink-arg=--ld-path=wild";};

      cargoBuildFlags = ["--package" pname];

      inherit stripAllList;

      meta = {
        inherit (cargoToml.package) description;
        homepage = "https://github.com/kaktu5/enclave";
        license = eupl12;
        platforms = ["aarch64-darwin" "aarch64-linux" "x86_64-linux"];
        mainProgram = pname;
      };
    })
