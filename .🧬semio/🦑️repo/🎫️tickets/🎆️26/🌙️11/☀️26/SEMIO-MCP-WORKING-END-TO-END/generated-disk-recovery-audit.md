# Ticket-generated disk recovery audit

Read-only inventory on 2026-12-17. No deletion was performed. `du -h -d 2` reports approximately 41 GiB under `🗑️generated`, but this is logical allocated usage and may include mounted or shared backing; it is not a promise of recoverable host free space.

No large candidate is established as both superseded and outside the protected set. Preserve:

- `coverage-native-target` (27 GiB) and `coverage-wasm-target` (7.7 GiB): retained build targets explicitly excluded from cleanup. `component-journey.md` references the native target's `debug/semio-os-mcp`; other reports map actual trace evidence to it.
- `ls` (5.0 GiB): the isolated `SEMIO_MACHINE_STATE_DIRECTORY` used in configured launcher provisioning/replay. It contains machine-state partitions; absence of an active reference has not been established, and the current launcher work makes it unsafe to classify as obsolete.
- `browser` (563 MiB), `prepared-bim` (197 MiB), `retained-bim` (373 MiB), and `described`/`described-bim-prepared` (55 MiB combined): model staging, actor/preparation or descriptor evidence. Existing Note/BIM staged models and current publications must remain intact.
- `coverage-wit-oracle` (83 MiB): contains its own target and build outputs. Its specific lifecycle and active use were not proven superseded, and the requested exclusion of retained Cargo targets applies.

A large set of older numbered compiler logs exists, but logs were explicitly excluded and their combined recovery is small relative to the large retained stores. The shallow inventory and ticket text-reference search cannot prove no live process, open file, hardlink, mount, or indirect script uses a candidate. Accordingly there is no recommended deletion from this bounded audit. Inspect current ownership and references again before considering any candidate; do not infer safety from a directory name or age.
