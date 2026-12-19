# Held-release healer: authority republish of stale puts (2026-12-18)

## Problem

Old, probation or retired publishers re-published stale content (stale `reassert` puts, held `publish-held` / `probation` puts). The coordinator held or refused them and kept its correct file. Because that file did not change, its daemon emitted no event (a put equal to the register head is dropped by the sender). Peers that had admitted the stale put kept the stale bytes for ever. `heldRestoreVerdictV1` answered `restored` ("current is already newer") and did nothing. About 2950 paths had a held put and about 2690 a stale reassert as newest event; ~580 files had to be republished by hand with a newline nudge (`worker-adoption-round4.md`).

## Fix (one mechanism, three languages)

The authority answers the stale event with a proper put (`reassert-authority`): its current file content as `put`, `base` = the stale content. A base that equals the head of a receiver is causal proof the writer saw it (`ringVerdictV1`, `staleWriterVerdictV1`, `admitV1`), so a peer that applied the stale put applies the answer, and a peer that never applied it sees the content it already has (noop). No `reassert` marker is written, so the echo rule (`echo-refused`) does not refuse it. The file is never written; no newline nudge.

| Part | Where |
|---|---|
| Schema (policy, verdict cases, request row) | `🔁️replica/🏛️authority/🧬️schema/🔣️.json` |
| Pure verdict + closed drop directory (`.cache/f/authority/*.batch`, rate limited, bounded, age-limited), plain `.mjs` + `.d.mts` | `🏛️authority/🟨️.mjs` |
| Rust twin (verdict, drop directory, `Replica::reassert_authority`, `held_restore_verdict`) | `🏛️authority/🦀️.rs`, mounted as `semio_framework_replica_engine::authority` |
| TypeScript engine step `reassertAuthorityV1`, daemon loop turn | `🔁️replica/🟦️.ts` |
| Rust daemon turn (`authority::take` -> `reassert_authority`, progress + published notices) | `🏃️daemon/🦀️.rs`, `🏃️daemon/📖️texts/🔣️.json` |
| Python oracle + vectors (121 cases) | `🏛️authority/🧪️tests/🐍️.py`, `🧫️fixtures/🔣️.json` |
| Healer verdict `heldRestoreVerdictV1` -> new `republish`, request writer, held-put rows | `🧷️sidecars/🚑️healer/🩹️held-release/…` |

### Healer

`heldRestoreVerdictV1`: when the coordinator file is a content different from the stale event and the event is the newest put of its path in the whole journal, the verdict is `republish` (was `restored`/`moved`); a not newest event stays `restored` (current is the base) or `moved`. `restore` (file holds the stale bytes) is unchanged. In the round a `republish` is only requested when the file content is the `newer` base or a content some origin put (a local unpublished edit stays `moved`). Held puts that stay refused for good (`reassert`, `no-event`, `no-blob`, `sender-changed` verdicts of `heldReleaseVerdictV1`) come back as `refused` rows of the held release round and are fed to the restore round, so a held put as newest event is answered the same way.

Limits: `maximumRepublishes` 200 per round, `maximumRepublishPending` 1000 waiting in the drop directory, the round deadline and cancellation; deferred events are carried in the restore state. Journal window for republish widened to `republishAgeMilliseconds` (7 d), a first run reads `republishFirstSegments` (16) segments back (the backlog drains over rounds through the byte cursor); `restore` keeps its 24 h limit (`aged`). Daemon side: `perTurn` 50 requests, at most one turn per `intervalMilliseconds` (1 s), request rows older than 24 h are dropped, requests the replica cannot answer now (publish ground, rebaseline) are written back. Progress: audit rows `requested` (notice `heal.reassert-authority`, EN+DE), round notice `heal.reassert-authority-round`, daemon notices `daemon.authority.progress` / `daemon.authority.published`, TS `progress` stage `authority`.

The daemon re-checks everything at answer time (`authorityVerdictV1`): the file must still be exactly the requested content and the register head, otherwise `moved`/`unregistered`/`gone`/... and nothing is written. The hlc of the stale event is merged into the clock so the answer is always newer.

## Root (peers and the authority hold verdict)

The authority's hold verdict already reaches peers as the retirement / probation record (`refuseRetiredPuts`, `probationPutVerdictV1`, `rejudge`); peers on current code refuse a `reassert` over a live head (`echo-refused`) and hold stale bases. The stale applications came from peers that judged before they saw the record or ran older code, so no further receiver rule can cover them: the republish is the convergence step. A separate shared per-put verdict ledger was not added (it would be a second hold protocol next to the retirement records and has the same race); open follow-up if the retirement record turns out too slow.

## Tests

- TS: `🏛️authority/🧪️tests/🟦️.ts` (fixture schema, verdict vectors, drop directory slice/interval/age, exact scenario: peer applied the stale put, authority file unchanged, `reassertAuthorityV1` writes a put on the stale base without `reassert`, peer converges, moved file refused), `🩹️held-release/🧪️tests/↩️restore.ts` (+4: stale reassert answered once without touching the file, superseded/local edit/dry run write nothing, rate limit + pending cap + cancel, refused held put), `🟦️.ts` (refused rows).
- Rust: engine `authority::tests` (fixture verdict, held restore fixture `restoreCases`, drop directory) and the scenario `a_stale_put_that_a_peer_applied_while_the_authority_kept_its_file_…` (three replicas, authority never follows).
- Python: `python3 -I 🏛️authority/🧪️tests/🐍️.py` and the held-release oracle regenerated (`restoreCases` 254).
