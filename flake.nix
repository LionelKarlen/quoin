{
  description = "Solidjs + Pocketbase flake";

  inputs = {
    nixpkgs.url = "github:nixos/nixpkgs?ref=nixos-unstable";
    utils.url = "github:numtide/flake-utils";
  };

  outputs =
    {
      self,
      nixpkgs,
      utils,
    }:
    utils.lib.eachDefaultSystem (
      system:
      let
        pkgs = import nixpkgs {
          inherit system;
        };
        cross = import pkgs.path {
          inherit system;
          crossSystem = {
            config = "x86_64-w64-mingw32";
          };
        };
      in
      {
        devShells = {
          default =
            with pkgs;
            mkShell rec {
              buildInputs = [
                libxkbcommon
                libGL
                wayland
                cross.windows.mingw_w64_pthreads
                pkgsCross.mingwW64.stdenv.cc
              ];
              shellHook = ''
                export LD_LIBRARY_PATH="$LD_LIBRARY_PATH:${builtins.toString (pkgs.lib.makeLibraryPath buildInputs)}";
              '';
            };

        };
      }
    );
}
