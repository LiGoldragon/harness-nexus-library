{
  description = "Shared Harness Nexus events and state transitions.";
  inputs.base.url = "github:LiGoldragon/build-base";
  inputs.ethos.url = "github:LiGoldragon/ethos-zero/75fa8a10689914efbead641e12c85e787e719a79";
  outputs = { self, base, ethos }: base.lib.workspaceOutputs {
    cargoNix = ./Cargo.nix;
    extraChecks = { pkgs, toolchain, ... }: {
      fmt = pkgs.runCommand "harness-nexus-library-fmt" { nativeBuildInputs = [ toolchain ]; } ''
        rustfmt --edition 2024 --check ${./src}/lib.rs ${./src}/identify.rs ${./src}/transition.rs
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
