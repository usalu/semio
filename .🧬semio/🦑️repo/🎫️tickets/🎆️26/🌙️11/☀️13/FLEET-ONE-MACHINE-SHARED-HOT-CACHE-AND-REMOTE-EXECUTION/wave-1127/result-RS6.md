ready to land: L11d, N7d, V1b, N4c, W3d (restaged 12/04 ~10:00, each queued after LP1b; N7c, D1, N4b re-pointed to N7d/N4c)

# RS6: attribution and fixes of the B071941 cumulative reds

The batch was never bisected; each red was traced to the stage that owns it, fixed at the root in that stage, and proved on its own in one shared overlay (`~/.l/3f08/boot-RS6`, nice 15, `BUN_RUNTIME_TRANSPILER_CACHE_PATH=0`, one process at a time, deleted at the end): the stage's own tests plus the tests it breaks, and a stage-restricted `tsc` (0 errors in stage files each time).

| Red | Owner | Root cause and fix |
|---|---|---|
| census tests import two missing modules (`language/error`, os vite artifacts) | V1 | both relative imports had one `../` too few (the test sits one level deeper than the module). Fixed. |
| census test failed after that | V1 | (a) its digest oracle ignored the manifest file that the group reader digests too: oracle now hashes `.semio-artifact.json` and `fixture.bin` per row; (b) a wrong-owner manifest closed the whole original admission ("first failure"), so the later rows could not be judged and the raw error escaped: the census now reads the manifest owner itself (bounded, 1 MiB) and reports `rejected` per row before the reader runs. |
| `⚡️caching/📖️texts` 1 failure | V1 | the law matches `refuseCachingV1("missing", "<literal key>", ...)`; a helper took the key as a variable. Two literal call sites with a shared data helper. |
| os `builder/vite/artifacts` 2 failures | V1 (caller test) and L11c (phase test) | both pass with the stages applied one at a time (V1: all callers keep `artifactInputs:` in the 5th argument; L11c: driver-stages cache callbacks unchanged). They were collateral of the missing census modules and the cumulative run. Only 2 env-bound tests (`SEMIO_TICKET_DIR` fixture sink) remain red here, also without the stage. |
| verdict tests TS18047 + 5 failing tests | N4 | (a) `refusal.verdict` is `CargoTestVerdictV1\|null`: non-null assertions; (b) the fixture crate lives under the test scratch below the checkout, so cargo read the repo `.cargo/config.toml` (rustc ingress, wrapper): the fixture environment now sets `CARGO_BUILD_RUSTC=rustc`, empty wrapper and the build dir; (c) two sessions share one receipt directory, so the "first failure" assertion looked at an arbitrary file: it now checks all `first-failure` files contain both `bad one` and `boom`. 6/6 pass. Also stale base `🎛️commands/🧪️test/🟦️.ts` 3-way merged onto live (0 conflicts). |
| `graph/generations/load/sealed-slice` 2 failures | N7 | live changed `if(sealed)` to serve the sealed generation unverified; with `sealedOnly` + `slice` that branch swallowed the selected slice, so an edit inside the closure never refused. Now `if(sealed&&slice===undefined)`: the slice goes through `refreshClosure`. 9/9 (sealed-slice + sealed-selection) and 126 existing load tests pass. |
| `tool-setup/hook-bound` 1 failure | W3a | the heartbeat law slept a fixed 130 ms and needed 3 beats: flaky under load. The hook now runs until 6 lines were spoken (10 s guard). Also fixed two TS2345 (`prepare` missing) in that test, TS2339 in `🧾️receipts` test (`held` typed as a refusal) and re-merged stale base of `⌨️command/🟦️.ts` onto live (live added `nativeToolVerificationReportV1`). 35 + 77 tool-setup tests pass. |
| L11c: typecheck timeout 600 s | L11c (load) | not a stage defect: `tsc` of its 3 files takes 36 s at load 30-40 in the overlay; the gate ran it in the cumulative run at load 50+. No change. |
| L11c: hub oracle "Not an oracle" | L11c | `oracle.orphan`: the oracle `.py` had no `__main__`. It is now an entry point: bare run self-checks two built-in cases (exit 0), `--stdin` is the mode the TS test uses (test passes the flag). 5/5 TS tests, 215 expects. |

## Ids (queue lines appended, all after LP1b)
- L11c -> **L11d** (`/Users/ueli/semio-wave-sp/1201/L11/c`), N7 -> **N7d**, V1 -> **V1b**, N4 -> **N4c**, W3a -> **W3d** (W3b landed, W3c queued). `stage.json` ids set to the queue ids.
- `after` columns rewritten: N7c (L12c,N7d), D1 (N4c,U5,R7d), N4b (U1c,U3f,N4c).
- Chain: N4b is a superset of N4. Its copy of the verdict test got the same three fixes and its `commands/test` base was 3-way merged onto live. N4b still holds one stale path (`🚪️launcher/🟦️.ts`) that SA1b stacks on (chain-dependent, not touched). D1 stale files are chain-held on N4's tree.
- No other queued stage was touched; nothing was in flight (checked right before the queue edit).

## Not fixed (not caused by these stages)
- `sidecar/🚦️ready` TS2339 (`drainGate`) and `🧭️invocation` TS2345 appear in the cumulative typecheck; no stage here touches them (live red recorded in the gate baseline).
- `cargo/🧪️tests/🟦️.ts` and `driver-stages/🧪️tests` "pre-capture component preparation": red on live too.
- V1 residual risk: the census test takes 25-37 s under load, above the 15 s `vite` suite budget noted by V1.
