{
  lib,
  buildEwmPackage,
  ewmi,
  ...
}: let
  inherit (lib.meta) getExe;
in
  buildEwmPackage {
    pname = "ewm";
    env.EWMI_EXE = getExe ewmi;
  }
