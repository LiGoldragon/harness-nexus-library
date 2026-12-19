{
  description = "Harness library 1.0.2: what the Harness Nexuses and the Capsule share, from vision harness-nexus 1.3.0.";
  inputs.base.url = "github:LiGoldragon/build-base";
  inputs.ethos.url = "github:LiGoldragon/ethos-zero/ab7a180db70193a0e6cd0a6e4467b49aab977e74";
  outputs = { self, base, ethos }: base.lib.workspaceOutputs {
    cargoNix = ./Cargo.nix;
    extraChecks = { pkgs, toolchain, ... }: {
      fmt = pkgs.runCommand "harness-nexus-library-fmt" { nativeBuildInputs = [ toolchain ]; } ''
        rustfmt --edition 2024 --check $(find ${./src} -name '*.rs' -not -path '*/generated/*')
        touch "$out"
      '';
      generated = pkgs.runCommand "harness-nexus-library-generated" {
        nativeBuildInputs = [ ethos.packages.${pkgs.stdenv.hostPlatform.system}.ethos-zero ];
      } ''
        export XDG_CONFIG_HOME=${./checks/configuration}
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
