# Replica Replay Loss Audit

At 19:33 UTC `repo replica status` reported synchronization off, daemon running (pid 32668), this machine retired, and 120,595 incoming events queued. `.cache/f/sync.json` contained `enabled: false`. Two independent scans at approximately 19:33:24 and 19:33:53 UTC found the same 949 top-level `.cache/f/lost` entries modified since 19:28 UTC. The latest directory mtime was 19:32:56.838424 UTC. This supports cessation of new lost entries during that observation interval; it does not prove that no writes of another kind occurred. The cutoff is local lost-entry directory mtime, not origin event time or a complete record of all replayed writes.

| Scope | Lost files | Latest entry mtime UTC |
|---|---:|---|
| `✏️s/🔌️plugins/📕️norm` | 919 | 19:32:55.722809 |
| `🧰️framework/🛍️products/🦑️repo` | 13 | 19:32:43.562522 |
| `🏢️semio-tech/🎡️play/🔨️modules` | 3 | 19:32:56.838424 |
| `🧰️framework/🔨️modules/🧵️job` | 3 | 19:32:43.838817 |
| `🧰️framework/🛍️products/💻️os` | 2 | 19:32:56.702176 |
| `🧰️framework/🔨️modules/🏃️process` | 2 | 19:32:56.725535 |
| `✏️s/Cargo.lock` | 1 | 19:28:28.974542 |
| `✏️s/🔌️plugins/🏙️bim` | 1 | 19:28:44.287855 |
| `🏢️semio-tech/🎡️play/📋️project.json` | 1 | 19:32:55.737283 |
| `✏️s/🔌️plugins/🎞️animate` | 1 | 19:28:44.309407 |
| `✏️s/🔌️plugins/✒️writer` | 1 | 19:28:28.960661 |
| `🧰️framework/🔨️modules/🛂️manifest` | 1 | 19:32:55.704452 |
| `✏️s/🔌️plugins/🌀️procedural` | 1 | 19:28:28.947504 |

Norm breakdown: EN 1998 842, ISO 16757 39, DIN 16798 20, DIN 18599 10, VDI 3805 3, EN 1993 1, DIN 4108 1, EN 1997 1, and two other Norm files. Directory-name origin labels: g1-server 780, g1-m05 143, g1-m01 16, g1-m08 4, g1-m06 4, g1-m15 1 and g1-m14 1. These labels identify lost-entry event origins, not proof of which process wrote each file.

No file path containing `coordin` appeared among the 949 recent lost-file paths. This does not establish whether other coordinator versions exist elsewhere in the tree or store; a broader traversal was stopped to limit contention. No process intervention, restoration or cleanup was performed.
