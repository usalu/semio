# Memory Package Source Lifecycle — 2026-12-10

The memory task executor now opens bounded source slots against the actual retained payload slot and generation. Each source carries a distinct generation and backend control; live sources prevent deletion. Drop-release requests are reclaimed on open, deletion, or backend close. Explicit close revokes the exact source. The fixed 32-slot table is included in backend backing credit.

Reads validate exact bounds, revalidate the source and retained payload for every copy and seal step, and copy through actual retained page fragments rather than assuming an aligned first page. A close or released owner prevents future read steps; partial output stays in the task writer until successful seal. Backend close drains source slots before payload pages. This is the memory implementation only and depends on the shared Core source owner and driver retirement protocol being correct. Other backends and authenticated Layout transport are not established by this change.

A neutral fixture covers fragment boundaries; Lodash independently returned [8,2,2,0,null], matching it. Rust tests were written for distinct simultaneous opens, stale slot reuse, drop-release, pinning of deletion, an actual cross-page executor read, close and delete. The Rust suite was not run under the host disk/build floor; this implementation remains compile- and runtime-unverified.

Files: memory/🧩️memory-executor-types/🦀️.rs, memory/📨️memory-task-executor/🦀️.rs, memory/🧰️memory-executor/🦀️.rs, memory/🦀️.rs, memory/🧪️tests/🔬️unit/payload-source.rs, memory/🧪️tests/🔬️unit/payload-source.json, and this note.
