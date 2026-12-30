# Checking packages on workers with "cargo carried"

29 December 2026, 21:35. Read in the source; **nothing of this has run yet.**

## Why not `repo fleet run … cargo check`

It checks the worker's own checkout. Pins and the source closure are declared for `cargo build` only, so nothing refuses when the worker's files differ from the hub's, and I found no `--locked` in its path. An old lock file could be rewritten in the checkout of a machine that sends.

## What `cargo carried` does

`repo fleet run --on <worker> cargo carried --action=check --configuration=prototype --parallelism=1 --lib --packages=<up to 64> --source=<folder> <workspace>`

- The files of the folder go to the content store once, in packs; later only what changed. The worker lays them into a lane of its own, compares every file by checksum, and compiles there. Its checkout is not touched.
- Always `--locked` and, for a check, `--keep-going`. An old lock file refuses; nothing is rewritten.
- `--parallelism=1` is a declared argument, so one compiler at a time can be asked for.
- The folder can be any folder: live, or live with a package laid over it. **So packages can be checked before they land,** and the worker's own state no longer matters.
- On 26 December a whole checkout was carried: 206,376 files, 458 packs, 983 MB packed.

## What has to be ready first

1. **Lock files that fit.** Norm's sixteen are from 28 December, before its landing. `🌎️hub/Cargo.lock` fits, but only 73 of 1,126 norm crates hang on the hub. So `repo stage lock` runs first for norm, `mit-bestand` and energy: metadata only, no compiler, on the hub after the graph.
2. **A source folder.** Live itself, or a copy with the packages laid over it. A new copy means some 200,000 new files on the hub, which its file service would notice; so after the graph, and one copy for everything.
3. **Room on the hub:** up to about 1 GB in the content store the first time, less for what the store already has.
4. **At most 64 packages per call.** Norm has 1,126 crates; either about 18 calls or one collecting manifest that depends on all of them.

## Order

First norm's `din18599` at 3,072 MB, measured. Then the rest of norm, m07's crate, `mit-bestand`, energy, FEM. A smaller booking only for chains whose largest measured compile is below 1,152 MB.

## Learned by trying, 29 December, 21:34 to 22:33 (no check has run yet)

- **Sending works:** 4,113 files, 21 MB, 4 MB packed, about 5 s.
- **The lock file can be made in the source folder:** `cargo update --workspace --offline`, then `metadata --locked`, through `repo cargo`; 16 s for `mit-bestand`. No overlay, nothing on live. Tool: `folder-lock.py`.
- **The folder must hold every manifest of the chain.** A line-based reader missed `[workspace.dependencies.X]` tables; the tool uses a real TOML reader now and refuses an incomplete folder.
- **`--on any` does not wait** when all machines are short: the client refuses at once.
- **"Excluded by cooling" is short and harmless:** the scheduler declines the call before it reaches the machine; the pauses (10 to 40 s, for jobs of a size) come from other small compile units there. Ask again after 20 s (scheduler's log, read by remote-cache-exec).
- **Room:** the report's available megabytes are not what counts; the machine's own ledger is narrower. Three refusals at 4,600 to 5,250 MB reported.
- **Largest measured compile:** m07's crate 438 MB, `mit-bestand` 957, all of norm and energy 2,535 (checks and builds mixed).
