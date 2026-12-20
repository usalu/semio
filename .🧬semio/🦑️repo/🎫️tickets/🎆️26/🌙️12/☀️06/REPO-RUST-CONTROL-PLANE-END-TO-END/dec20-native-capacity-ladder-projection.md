# Native capacity ladder projection

The native grant receipt answers an authenticated resident service’s serve marker by adding `servingSinceMs` to its `<id>.ladder` publication. A rebuild marker stays pending until the grant can carry its full build reservation. The owner then removes `servingSinceMs` from the sidecar or removes the now-empty sidecar. A concrete live, current-format resident-service grant had an ordered serving publication in read-only run `20261220T060031851Z-86405-iilkel`.

The native ledger roster and capacity-status reader both previously omitted the ladder while the managed reader already merged the schema-defined fields. Both native paths now use the capacity-ledger reader for the same closed, 4 KiB projection. The reader opens the grants folder by its physical descriptor and observes only a regular, single-link sidecar on that device. The native status projection additionally requires the existing positively observed process identity, the current format marker, an exact re-observation of the base grant and an unchanged sidecar identity. The locked ledger path uses its existing current-format grant and writer lock.

The sidecar accepts only the authored `GrantLadder` fields and rejects duplicate scalar keys. A publication older than admission or newer than the observation leaves the base row intact. A serving timestamp must lie between admission and sidecar publication and belong to an interactive service. An existing rebuild booking, rebuild phase or lending state suppresses the serving override. A pending rebuild request continues to yield the owner’s current serving state. An acknowledged rebuild restores the original reservation facts while retaining other valid ladder fields. No sidecar can amend the reservation, owner identity or a rebuild booking.

Bun run `20261220T060006374Z-85364-p6qp9p` passed two suites with 68 assertions. SQLite independently reproduced all 16 neutral projections and the existing explicit-owner accounting vectors, and Ajv admitted the valid sidecar shapes. The Rust fixture exercises serving, pending rebuild, acknowledged rebuild and a hard-linked sidecar through both entry paths. It also checks that the status path refuses a mismatched base identity. The current manifest and lock row resolve to the capacity-ledger package in `20261220T060006219Z-85365-dhf3oh`. Rust syntax parsed in `20261220T060100648Z-87484-y6mbjh`. The Rust fixture has not been compiled or run. No Cargo, installation, receipt writer or charging-rule change was involved.

## Pinned metadata verification attempt

The [verification driver](./dec20-capacity-ladder-native-probe.py) joined completed compiler publications from lane `q02cf8b` to exact Rust dependency SVHs and completed-unit receipt digests. The final inventory validated 104 metadata and proc-macro members totalling 77,283,643 bytes, with a unique digest for each direct dependency in `20261220T060720322Z-2697-4dpcdg`. The driver stages verified byte copies only after capacity admission.

The retained producer did not emit capacity-run-child or capacity-ledger metadata. Its status context also predates the new charge evaluator call. The scoped driver therefore emits metadata for the live decision, child and ledger, type-checks the actual ledger fixture, and then checks the actual Fleet context with the live status module. It produces no code for linking and does not invoke Cargo.

The single 512 MB grant request in `20261220T060634110Z-958-tj6f98` saw three earlier waiters and negative 315 MB of effective headroom. It was cancelled while waiting, exited 130 and produced no compiler output or staged files. The current ladder, native status and both fixture Rust sources parsed with the independent Rust grammar in `20261220T060733019Z-3279-d95uo9`. Native type checking remains pending.

When capacity admits the probe and the completed artifacts are retained, this command repeats the exact metadata verification.

```sh
repo capacity run --memory=512 --language=en -- \
  repo tools exec --light python -- '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/REPO-RUST-CONTROL-PLANE-END-TO-END/dec20-capacity-ladder-native-probe.py' \
  .cache/f/runs/20261220T045512975Z-30576-y0icxd/output.log \
  '/Users/ueli/.l/3f08/x/p-16c1dec9/m/u/l/q02cf8b/release/build' \
  '/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc' --compile
```

The success receipt includes `Checked semio_framework_capacity_ledger native fixtures with Cargo-free pinned metadata.` and `Checked semio_framework_repo_fleet_status_reader_context with Cargo-free pinned metadata.`.
