{ config, inputs, ... }:
{
  perSystem =
    { system, pkgsDev, ... }:
    {
      devShells.default = pkgsDev.mkShellNoCC {
        packages = [
          (pkgsDev.rust-bin.stable.${pkgsDev.rustc.version}.default.override {
            extensions = [
              "rust-analyzer"
              "rust-src"
            ];
          })
          pkgsDev.cargo-hakari

          pkgsDev.nixfmt
          pkgsDev.treefmt

          pkgsDev.mpv-unwrapped.dev
          pkgsDev.pkg-config
        ];
      };
    };
}
