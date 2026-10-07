{buildEwmPackage, ...}:
buildEwmPackage {
  pname = "ewmi";
  stripAllList = ["bin"];
}
