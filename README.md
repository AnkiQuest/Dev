# AnkiQuest/Hosting

The NixOS configuration of the host that serves ankiquest.org.

It is mounted as a git submodule in float3/nixos, and `configuration.nix` imports roles and modules from there through the `paths` argument, so it only builds there. To change the server: commit here, then commit the new submodule revision in float3/nixos and deploy from there (see its README).

- `configuration.nix`: the host, nginx, ACME and the AnkiQuest service settings.

The history up to the split comes from float3/nixos.

## Licence

AGPL-3.0-or-later ([LICENSE](LICENSE)).
