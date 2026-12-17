# Hub Offline Metadata Route

The compiler ingress policy names `repo cargo --store=shared --configuration=prototype` as the authenticated Cargo launcher. A direct `repo capacity run … cargo metadata` is only a capacity grant, not compiler-store authority; full metadata asks Cargo's configured compiler for `-vV` and is refused. The existing report records that the installed native Cargo launcher instead required an unavailable `fixed.dmg` for this state. The live TypeScript storage selector supports `SEMIO_NATIVE_STORAGE_BACKEND=directory-partition`, but that fact alone does not establish that the installed native launcher's image-shard implementation accepts the existing directory backing; its shard schema still names `fixed.dmg`. No backing was created, reset or moved.

A separate documented non-build tool path was checked under 256 MiB admission, the existing isolated state, `SEMIO_NATIVE_STORAGE_BACKEND=directory-partition`, `SEMIO_REPO_SELF_REINSTALL=off` and an offline locked Hub manifest:

`repo capacity run --memory=256 --cpu=1 -- repo tools exec --light cargo -- metadata --offline --locked --format-version 1 --manifest-path '🌎️hub/Cargo.toml'`

Run `20261217T115606700Z-53370-efee52` exited 101. Its `rustc -vV` request reached the configured default ingress, which refused because the tool invocation did not supply the authentic enforcing store and directed the caller back to `repo cargo`. No full resolved graph was returned. Earlier `--no-deps` output confirms workspace-manifest loading only and does not settle the selected transitive graph. The live build tool's fallback to stored generation `bab628313ee1` was reported during this probe.

A successful metadata-only graph requires a repository-issued compiler/store authority that supports the existing directory-partition state, or an already eligible authenticated owner that exposes its graph without beginning a build. Neither was established in this investigation. Direct compiler environment overrides would bypass the ingress and were not used.
