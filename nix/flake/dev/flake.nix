{
  description = "Recall (Development)";

  inputs.crane = {
    url = "github:ipetkov/crane/master";
  };

  inputs.flake-parts = {
    url = "github:hercules-ci/flake-parts/main";
    inputs.nixpkgs-lib = {
      follows = "nixpkgs";
    };
  };

  inputs.nixpkgs = {
    url = "github:NixOS/nixpkgs/nixos-unstable";
  };

  inputs.systems = {
    url = "github:nix-systems/default/main";
  };

  # Development only.
  inputs.flake-compat = {
    url = "https://git.lix.systems/lix-project/flake-compat/archive/main.tar.gz";
    flake = false;
  };

  inputs.rust-overlay = {
    url = "github:oxalica/rust-overlay/master";
    inputs.nixpkgs = {
      follows = "nixpkgs";
    };
  };

  outputs = _inputs: { };
}
