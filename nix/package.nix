{
  craneLib,
  lib,
}:
let
  src = lib.fileset.toSource {
    root = ../.;
    fileset = lib.fileset.unions [
      ../Cargo.toml
      ../Cargo.lock
      ../crates
    ];
  };

  commonArgsWithoutArtificats = {
    inherit src;

    strictDeps = true;
    __structuredAttrs = true;
  };

  cargoArtifacts = craneLib.buildDepsOnly commonArgsWithoutArtificats;

  commonArgs = commonArgsWithoutArtificats // {
    inherit cargoArtifacts;
  };
in
craneLib.buildPackage (
  commonArgs
  // {
    cargoTestExtraArgs = "--workspace";

    meta = {
      description = "Minimal music player";
      homepage = "https://github.com/StarryReverie/recall";
      mainProgram = "example-app";
      license = lib.licenses.gpl3Plus;
      maintainers = [ ];
    };
  }
)
