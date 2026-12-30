# 🧵️ Assemble repair: faults that hold whatever the numbers say

`assemble-repair.patch` applies on the live tree with turn 17 (`patch -p1`). **Not live, not compiled and not measured yet.**

## What it changes

- **One `Shared` for all hosts of a seal** (`inputs/precision/host.rs`): the Cargo manifest list and the crate index are built once, each manifest is parsed once, inherited dependencies are resolved once and each file's imports are scanned once. The map of each table is locked only to find an entry, so hosts on different threads do not wait for each other's parse. The assemble loop itself is still sequential: its `Walker` and `Session` cannot be shared between threads.
- **Memory, same output bytes:** `private_reader::keep` streams borrowed projects instead of cloning all of them into one buffer. The plain seal writes each fragment as it is built and streams the assembly into a temporary file that is renamed to its digest.
- **The plain seal takes its lease before the build**, because it now writes while building. A second seal waits for the build too, not only for the writes.
- **Guard test** `walks_and_parses_grow_with_the_files_not_with_the_projects_that_ask` with `inputs/precision/shared-host.json`: 3 and 30 projects, one walk, one parse per manifest file, one scan per file. No clock.

## Left open

- The custody publication (`custody::publish`) still holds all documents: it claims the store only after the build, and streaming there changes that protocol.
- The assembly's `end` row and its edge list are still built in memory.

## The three copies in the sealed output (a step of its own, needs a format change)

Traced by searching the sources, not by watching a run.

| Copy | Written by | Read by | For |
| --- | --- | --- | --- |
| `query.json` (all projects, plain JSON, with path stamps) | `private_reader::keep` | `private_reader::read`, one caller: `serve_private_projects` in the script runtime | `show projects`, which prints only the **names** |
| `generations/o/<digest>.json.br` (one per project, stored uncompressed) | `seal` | `🕰️generations` documents and store code (TypeScript) | loading single projects, delta refresh, retention |
| `generations/o/<digest>` assembly (all projects in one stream) | `seal` | Rust `🗂️queries` and `🔍️projection/🧩️assembly` through `projectFrames` offsets; checked by `assembly.sha256` | whole-graph queries and task plans |

First candidate for that step: `query.json` needs only the names and the stamps for its one reader.
