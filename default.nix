let
	pkgs = import <nixpkgs> {};
	fenix = import (fetchTarball "https://github.com/nix-community/fenix/archive/main.tar.gz") { };
in
	pkgs.mkShellNoCC rec {
		buildInputs = with pkgs; [
			openssl
			pkg-config
			libxkbcommon
			libGL
			wayland
			fenix.stable.cargo
			fenix.stable.rustc
		];

		LD_LIBRARY_PATH = "${pkgs.lib.makeLibraryPath buildInputs}";
	}
