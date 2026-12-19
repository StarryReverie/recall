{ config, ... }:
{
  flake.overlays = {
    default = config.flake.overlays.recall;
    recall = import ../overlay.nix;
  };
}
