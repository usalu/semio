# F1: image-tool sweep under 🔨️modules/🏃️process

Ban scan (`hdiutil|diskutil|diskimagesiod|.dmg|.asif|.sparseimage|.sparsebundle`) is empty for the slice.

Done:
- `fixed.dmg` renamed to `fixed.dir` in production, tests and fixtures (state, handoff, cleanup import, birth import, boot, cache fixtures).
- `🧹️whole` evidence: the darwin special case is gone in TS, the Python oracle and the fixture (volume `v` is expected on every platform).
- Deleted: `🪪️backing` (ASIF/raw format module and its public mirror, no importers), 7 dead `nativeBuild.*` image texts, the `hdiutil`/`diskutil` tool entries (registry runtime subset regenerated), sandbox `kernel-image` guard (guard, schema, oracle, fixtures, tests), lease policy entry `native-image-attach`, scratch-root disk-image tests and the `attachedDiskImagesV1`/`detachDiskImagesUnderV1` re-export.
- Storage schema `ImageProtocol`: information/attach/recheck/reclaim/mount program keys removed.
- Storage gate: image grow removed (TS, Rust twin, schema, Python oracle, fixtures, tests, `growStorage` port of the component-pass driver).
- Tests moved from `openNativeImageStorageV1` to `openNativePlatformStorageV1` (platform alias).
- Tools tests use `micromamba`/`tar` where they used `hdiutil`.

Left (outside the ban, large):
- Host sample field `attachedImages` / policy `attaches` / metric `host.images.attached`: about 100 files across host-capacity (TS, Rust, fixtures), metrics and agent-sessions. Dead after the spawner removal; needs one schema-first sweep.
- `🧱️fixed` tests still carry a `directory:false` inventory variant (now identical filename).
- The tools runtime subset (`🗜️runtime/🔣️.json`) changed digest: the native test-file planner (Rust) must be rebuilt.
