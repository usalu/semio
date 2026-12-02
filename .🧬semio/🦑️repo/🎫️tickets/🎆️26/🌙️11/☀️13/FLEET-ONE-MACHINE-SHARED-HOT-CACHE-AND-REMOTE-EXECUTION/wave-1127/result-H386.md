ready to land: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H386/stage (3 files, no `after`; `repo land check` all gates passed, nothing applied)

# H386: `repo cargo -p <crate>` for every crate of any workspace

## Why xlsx-base was "unknown"
`repo cargo` ran cargo in the cwd workspace (root) and never looked at `-p`. The xlsx standards crates (e.g. `semio-s-artifact-stdio-xlsx-base`) are members of the nested workspace `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/Cargo.toml`, not of the root one, so cargo refused them. `xlsx-base` itself is a shorthand, not a package name. The older admission resolver (`cargoRepositoryPackages`, 4763 packages, 219 s under load) is not on the `repo cargo` path and misses 56 crates (mutation bridges) because of exclude patterns.

## Change
- New `🏃️process/🦀️cargo/🧭️package-owner`: `cargoOwnedRequestV1(root,cargo)` maps every `-p/-pX/--package X/--package=X` (version suffix dropped) through the Rust ownership graph (`rustReadCratesV1`) to the workspace manifest and inserts `--manifest-path`. Unchanged: explicit manifest, no selector, glob, registry/unknown names. Refused (en+de): packages of different workspaces, one name in two workspaces.
- `⌨️command/🦀️cargo`: applies it to the launch request before `launchRepositoryCargoV1` (admission/offload path unchanged).
- Tests (4, 9672 expects, 163 s): every crate of the Python-oracle fixture in 5 selector spellings; passthrough/refusals; duplicate name; every one of the 4819 crates of the live checkout resolves to its workspace manifest (exists on disk), duplicates must be refused; xlsx-base crate pinned. Run outside land (live copies removed afterwards).

## Proof
- `repo land check` (SEMIO_LAND_CACHE clone overlay): limits, dangling-imports, debug-lines, typecheck (313 s), suite-law (539 s), tests (405 s) passed.
- NOT proven: a real `repo cargo check -p semio-s-artifact-stdio-xlsx-base`: the stage is not applied live, and the explicit-manifest equivalent could not start because the cas volume is full (ENOSPC, 32 MiB free; ingress needs 16 GiB). Log: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H386/cargo.log. Run after landing: `repo cargo --store=shared --configuration=prototype -- check -p semio-s-artifact-stdio-xlsx-base --lib`.
- Slip: I briefly edited the live command file and added the new module live to run the test; both were reverted/removed (live file clean, hashes of the base are the original).
