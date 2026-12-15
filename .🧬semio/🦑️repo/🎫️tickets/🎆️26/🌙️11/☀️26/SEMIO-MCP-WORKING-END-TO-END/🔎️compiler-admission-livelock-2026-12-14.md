# Compiler admission livelock on an idle 16 GB Mac (2026-12-14)

Source: `🗑️generated/gwc12.txt` (runs 1-9 of `repo cargo ... test -p semio-os-mcp-plugin-runtime`).

## Root cause

The growth of the build's own cargo grant (`unit-growth:<parent>`, e.g. +3081 MB for `semio_os_mcp_tools_inference`) waited with spare 17 MB although the host was otherwise idle (`1 running` = the very parent, 2677 MB reserved, 355 MB resident). The light-lane loan (`lend_lane` / `lendHostLaneV1`) lends the idle 2048 MB lane to the head of the line at once only when nothing runs (`alone`) and no small grant sits in the lane. The growth's own parent counted as a running grant, so the host never read as alone: the growth could only borrow the lane after `headOfLineMilliseconds` (300 s), but the broker gives up after 120 s (`admission-tempfail`) and `repo cargo` retries. 120 s < 300 s forever: a livelock.

## Fix

`decision/🟦️.ts` (`lendHostLaneV1`) and the Rust mirror `decision/🛤️light-lane/🦀️.rs` (`lend_lane`): the parents of waiting growth requests (`unit-growth:<id>`) are removed from the `alone` test and from the small-grant-in-lane test. A growth of the only running grant therefore borrows the idle lane at once (reason/rule `lane-loan`); with any other running grant it still waits (or borrows after the head-of-line patience).

## Tests

- Shared vector file `🧪️tests/🎟️lane-loan/🧫️fixtures/growth.json` (16 GB, 8886 MB available, 2448 MB compressed, 3276 MB floor, 2048 MB lane, parent 2677/355 MB, growth 3081 MB): idle host admits as `lane-loan`; with another running grant the growth waits for `memory`.
- TS: `🧪️tests/🎟️lane-loan/🌱️growth.test.ts` (fails with the old decision file, passes now).
- Rust: the mirror change compiles and the existing `lane-loan` Rust test passes. A Rust test on `growth.json` was tried and dropped: the Rust evaluator (raw policy json) admits that growth as `fits` even before the change and even with a second grant running, so it cannot show the loan; the Rust decision and the TS decision differ here and the live daemon path should be checked after the reinstall.

## Not changed

The broker tempfail loop keeps its 120 s bound; the queue age of a retried growth already carries over (`queuedSinceMs`). Backups: `🗑️generated/flight67-backup/admission-livelock/`.
