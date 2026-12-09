# ⏱️ Baseline Timings (2026-12-06, mac, before rewrite)

| command | wall | path |
|---|---|---|
| repo --version / --help | 0.03 s | native Rust launcher |
| repo goal list | 0.08 s | native |
| repo session list | 0.03 s | native (prints run banner) |
| repo ticket list | 7.8 s | bun/TS |
| repo fleet status | 6.9 s | bun/TS |
| repo doctor | 6.4 s | bun/TS |
| repo show projects | 38 s, rc=1 | bun/TS graph |
| repo claim list | 61 s | bun/TS + fleet store |
