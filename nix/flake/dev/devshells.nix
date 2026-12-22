{ config, inputs, ... }:
{
  perSystem =
    { system, pkgsDev, ... }:
    {
      devShells.default =
        let
          buildInputs = [
            pkgsDev.fontconfig
            pkgsDev.freetype
            pkgsDev.expat

            pkgsDev.mpv-unwrapped.dev
          ];

          runtimeDependencies = [
            pkgsDev.libGL
            pkgsDev.vulkan-loader

            pkgsDev.libX11
            pkgsDev.libXcursor
            pkgsDev.libXi
            pkgsDev.libXrandr
            pkgsDev.libxkbcommon
            pkgsDev.wayland

            pkgsDev.fontconfig
            pkgsDev.freetype
            pkgsDev.expat
          ];
        in
        pkgsDev.mkShellNoCC {
          packages = buildInputs ++ [
            (pkgsDev.rust-bin.stable.${pkgsDev.rustc.version}.default.override {
              extensions = [
                "rust-analyzer"
                "rust-src"
              ];
            })
            pkgsDev.cargo-hakari

            pkgsDev.nixfmt
            pkgsDev.treefmt

            pkgsDev.pkg-config
          ];

          env = {
            LD_LIBRARY_PATH = pkgsDev.lib.makeLibraryPath runtimeDependencies;
          };
        };
    };
}
