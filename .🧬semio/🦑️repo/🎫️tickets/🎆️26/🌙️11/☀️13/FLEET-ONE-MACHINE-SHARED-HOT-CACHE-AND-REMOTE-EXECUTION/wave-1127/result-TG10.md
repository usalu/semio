# TG10: The Snapshot Seed As A Fleet Job

Stage: `/Users/ueli/semio-wave-sp/1206/TG10` (queued `TG10 ... TG8,TG9`, precheck OK, 16 files, 5 new). It bases on TG9's gates and seed files, hence the second `after`.

## How gate changesets are shipped (read first)
The land gates reach the fleet through `landRemoteFleetV1` and `offloadCheckoutTestV1`: a request (digest, replica cut, language, budget, optional overlay delta) is the one input file of a scheduler action pinned to an idle Ready worker, the worker runs `repo typecheck|test-file` in an overlay of its replica and answers a result file. The generic remote-operation framework (`🛰️remote-operation`) does the same for any catalogue operation marked `remote: allowed`. The answer carries only a 48 KB `result` record and bounded tails; it cannot carry declarations, which is why this stage adds a bounded `pack` to the answer.

## What was added (schema first)
- Catalogue: `land` gets `remote {verb: seed, capability: seed, returns: pack, args --json and 1..512 paths}`; the id `land seed` resolves to `repo land seed --json -- <paths>`; never a shell string. Catalogue schema gets `returns: pack`; remote-operation schema gets capability `seed`, limit `maximumPackCharacters` 6000000 and the Result property `pack`.
- Worker (`remote-operation/👷️worker`): for an operation with `returns: pack` the `pack` string of its JSON stdout is lifted into the answer (bounded, removed from `result` and the stdout tail).
- New module `🛰️typecheck-seed-fleet` (schema with Policy, Entry, Pack, en/de Texts):
  - `landSeedFleetPackV1`: the worker's snapshot as gzip + base64, entries in file order, cut by a raw byte budget (halved until the encoded pack fits the character budget).
  - `landSeedFleetUnpackV1`: takes over an entry only when its source digest equals the digest of the local source, under names derived locally (never from the pack), unsound paths and extensions refused, entry limit kept, index replaced atomically.
  - `landSeedFleetOfferV1`: runs the job through an injected port; progress and outcome noticed in en/de; outcomes `seeded`, `refused` (fault, failed exit, empty or stale pack, thrown error), `cancelled` (signal or fault `cancelled`).
  - `landSeedFleetPortV1`: the production port, `runRemoteOperationV1` with target `any` + capability `seed` + headroom of the grant, the signal for cancellation and `onProgress` for progress.
  - `landSeedFleetCliV1` (`repo land seed`): the worker side; captures the checkout's own type check request (script, configuration) without compiling, runs the same lock/grant/watch seed run over the roots, answers `{version,entries,pack}`.
- Seed: the detached child gets `fleet:true` from the gate, offers the run to the fleet first (`ports.fleet`), and runs locally under the host grant only when the fleet refuses. `landSeedStartV1` no longer decides placement before spawning (the old boolean port is gone).

## Proof
- Vectors (job roots, byte cut, acceptance, names, merge with stale/missing/escaping/forged entries) match an independent Python oracle; 7 tests green (schema, vectors, merge, bounded pack round trip, fake worker offer with 7 refusal shapes and both languages, seed run fleet-first / refuse-then-local / cancel, catalogue resolution refusing `..` and absolute paths); seed tests 8 green; lease-custody, operations and the remote-operation catalogue test (expected list now includes `land seed`) green. In the overlay 5 upload-timeout tests of that file fail because a peer's uncommitted edits of live are not in the stale overlay (not touched by this stage). The type check gate on the changed files passes (roots + seed-fleet; imports of `🧺️batch` show peer errors from the stale overlay).
- Real fleet attempt: not made. `/Users/ueli/semio-wave-sp/.proof-slots/fleet-down` is present (the fleet is paused). The production port is therefore proven only against the fake worker; the first real run is the next landing on a machine with an idle `seed` worker.

## Known limits
- No worker advertises the capability `seed` yet; until one does, the offer is refused with `no-capability` and the local run follows (noticed, harmless).
- The job carries at most 512 roots (catalogue limit); the union ledger of TG9 may hold more, so the head of the sorted union is sent and the local run covers the rest on a later landing.
- Precheck: N3h and FQ2c2 were already conflicted before this stage; TG10 adds an overlap on the remote-operation and operations schema files for them.
