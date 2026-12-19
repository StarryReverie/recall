final: prev:
let
  craneLib = prev.craneLib or ((import ../.).inputs.crane.mkLib prev);
in
{
  example-app = prev.callPackage ./package.nix {
    inherit craneLib;
  };
}
