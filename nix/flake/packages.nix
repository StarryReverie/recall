{ inputs, ... }:
{
  perSystem =
    { config, pkgs, ... }:
    {
      packages = {
        default = config.packages.recall;

        recall = pkgs.callPackage ../package.nix {
          craneLib = inputs.crane.mkLib pkgs;
        };
      };

      legacyPackages = config.packages;
    };
}
