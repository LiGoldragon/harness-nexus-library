{
  description = "Harness library 1.0.0: what the Harness Nexuses and the Capsule share, from vision harness-nexus 1.2.0.";
  inputs.base.url = "github:LiGoldragon/build-base";
  inputs.ethos.url = "github:LiGoldragon/ethos-zero/ab7a180db70193a0e6cd0a6e4467b49aab977e74";
  outputs = { self, base, ethos }: base.lib.workspaceOutputs {
    cargoNix = ./Cargo.nix;
    extraChecks = { pkgs, toolchain, ... }: {
      fmt = pkgs.runCommand "harness-nexus-library-fmt" { nativeBuildInputs = [ toolchain ]; } ''
        rustfmt --edition 2024 --check ${./src}/lib.rs ${./src}/transition.rs
        touch "$out"
      '';
      generated = pkgs.runCommand "harness-nexus-library-generated" {
        nativeBuildInputs = [ ethos.packages.${pkgs.stdenv.hostPlatform.system}.ethos-zero ];
      } ''
        mkdir -p "$PWD/configuration/nexus"
        echo '{ 4096 4096 4096 }' > "$PWD/configuration/nexus/ethos-zero.datom"
        export XDG_CONFIG_HOME="$PWD/configuration"
        ethos-zero "Generate.{ [ ${./ethos}/library.ethos ] $PWD/generated }"
        diff -u ${./src/generated/library.rs} generated/library.rs
        touch "$out"
      '';
    };
    memberChecks = { check, ... }: {
      harness-nexus-library = check "harness-nexus-library" [ "datom" ];
    };
  };
}
