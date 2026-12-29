{
  description = "Shared Harness Nexus events and state transitions.";
  inputs.base.url = "github:LiGoldragon/build-base";
  inputs.logos.url = "github:LiGoldragon/logos-zero/750804a0b434367d558c5fd5ab0a198effc6ccd2";
  outputs = { self, base, logos }: base.lib.workspaceOutputs {
    cargoNix = ./Cargo.nix;
    extraChecks = { pkgs, toolchain, ... }: {
      fmt = pkgs.runCommand "harness-nexus-library-fmt" { nativeBuildInputs = [ toolchain ]; } ''
        rustfmt --edition 2024 --check ${./src}/lib.rs ${./src}/identify.rs ${./src}/transition.rs
        touch "$out"
      '';
      generated = pkgs.runCommand "harness-nexus-library-generated" {
        nativeBuildInputs = [ logos.packages.${pkgs.stdenv.hostPlatform.system}.logos-zero ];
      } ''
        mkdir -p "$PWD/configuration/nexus"
        echo '{ 4096 4096 4096 }' > "$PWD/configuration/nexus/logos-zero.datom"
        export XDG_CONFIG_HOME="$PWD/configuration"
        logos-zero "Generate.{ [ ${./logos}/library.logos ] $PWD/generated }"
        diff -u ${./src/generated/library.rs} generated/library.rs
        touch "$out"
      '';
    };
    memberChecks = { check, ... }: {
      harness-nexus-library = check "harness-nexus-library" [ "datom" ];
    };
  };
}
