## This repository

AnkiQuest-Hosting is the NixOS configuration of the host that serves ankiquest.org. It is private.

- **Layout.** `configuration.nix`: the host, nginx, ACME and the AnkiQuest service settings. `launch.sh`: creates the machine at the cloud provider.
- **Not a flake.** It is mounted under `nixos/hosts/` in float3/nixos as a git submodule, and `configuration.nix` imports roles and modules from there through the `paths` argument, so it only builds inside float3/nixos: float3/nixos's README gives the build command.
- **Changing the server.** Merge the change here, then commit the new submodule revision in float3/nixos and deploy from there (see its README). Deploy only when hill asks.
- **Secrets** are plain files on the host, never in this repository.
- **Checks to run** before pushing: `nix run github:AnkiQuest/AnkiQuest-Dev#formatter.x86_64-linux -- --check .` and `shellcheck launch.sh` (the CI workflow runs both), and the host's build from a float3/nixos checkout with this branch in the submodule.
