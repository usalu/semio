# Rustc Identity Startup Profile

Original public run 20261216T230024013Z-1439-9jbq70 succeeded in 10,214 ms, with inherited output and no phase profile; the delay cannot be retrospectively assigned.

A read-only repeat with SEMIO_REPO_SELF_REINSTALL=off and SEMIO_REPO_PROFILE=1 succeeded in run 20261216T230226894Z-2958-yy4tuz. The dispatcher profile totaled 64.4 ms: mesh ensure 32.7 ms, native tools handling 13.6 ms and script runtime door 16.5 ms. The child profile totaled 1,084.8 ms, with cli.run 856.2 ms and 228 ms uncovered. The trace shows native tools routing falling through the script runtime door; the warm run does not reproduce the original 10.2 seconds.

## Side-by-side query profile and native registry read

The four-route probe in `20261216T230242254Z-3096-3usa6o` measured public root version at 19.9 ms, rustc sysroot at 6,758.1 ms, rustc compiler version at 5,566.1 ms, and rustup compiler location at 6,267.2 ms. Each query returned zero. All three tool queries fell through to the managed launcher. Their native dispatch intervals were 79–198 ms and the managed `cli.run` intervals were about 1.1–2.0 seconds. The remaining wall time and the first native refusal of the installed binary are still unassigned.

Native tool execution now makes authorization and stale-contract decisions using one physical registry read. The refusal formerly reread the registry up to twice, which cost additional I/O and could compare different file generations during a live replacement. The fallback profiler now records only the typed refusal code, with no path or operand fields. The active installed generation predates this trace change.

The exact native registry module with authenticated q7 archives passed all three Rust tests in `20261216T231634015Z-18905-ue9lto`. Independent SQLite structured JSON observations matched all seven cases in `20261216T231739911Z-24975-rz75rg`. Scoped Rust parsing and diff checks passed in `20261216T231805324Z-27872-o3oox6`. [Native archive evidence](registry-observation-q7-evidence.md)
