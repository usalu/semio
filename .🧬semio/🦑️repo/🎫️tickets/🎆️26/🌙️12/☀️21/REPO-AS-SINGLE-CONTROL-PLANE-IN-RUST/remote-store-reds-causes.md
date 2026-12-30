# red-tests.md row 18: the 24 remote-cache and unit-cache reds, by cause (22 Dec)

Run without any store (all `SEMIO_REMOTE_CACHE_*` unset), one file at a time, `bun` on PATH. No case observed serving a wrong build result.

## Repaired, green (10 cases)
| cause | cases | verdict and change | guard proof |
| --- | --- | --- | --- |
| refusals became catalog errors (`2dab52f`, 9 Dec); the mirror still matched the old English message | mirror 2 | **code wrong**: a refused redirect was answered as "upstream unreachable" with a 307 to the registry, which lets the client follow the refused redirect itself. Now matched by refusal key | the two tests are unchanged |
| the outage check of the spool sweep was dropped in `a4148354` (17 Dec) | registry 3 | **code wrong** (workers started against a cache known to be down): check restored, `now` passable; tests pass the new `scope` and await | check disabled: the outage case fails |
| keep-value ordering (`a849835`, 30 Nov) is newer than the graph-class expectations | graph-class 2 | **test outdated**: the competing head now ties on size, so age decides | graph protection removed: fails |
| uploader starts at the filesystem root (`a4148354`) | uploader cwd 1 | **test outdated**: the root keeps less busy than the cache root | `cwd: process.cwd()`: fails |
| volume relief runs in a maintenance child (`1495e8a`) | volume-relief 1 | **test outdated**: asserts both halves of the binding | binding renamed: fails |
| load | lag 1 | passes unchanged | — |

## Not repaired (14 cases)
| cause | cases | finding |
| --- | --- | --- |
| `95907161` (775) brought tests and helper modules of an upload policy that no commit implements: no gate in the drain loop, no handling of 401/403, no `UploadGate`, `layout.gate`, `denied*` limits or `pinMaximumBytes` in the fleet schema | gate 5, denied 2, pin-plan 1 | **code missing**. Present effect: `uploadDeniedV1` is always false (`layout.gate` is undefined), `gateDelayV1("denied")` is NaN, and a refused uploader does not end (the denied tests hang 120 s). Needs the implementation plus a schema change that Rust embeds (a turn) |
| `casOwnedVolumePartitionV1` removed in 775 | status-contract 1 | belongs to the image / backing decision, as the other owned-volume tests |
| server bound is judged on the real disk; pressure was added after the tests | blob-bound 2 | not diagnosed to the end: the "cap" case gets 0 because this Mac is short of space (test needs its own measure); the "shrinks" case expects a cap above 100 GiB and the budget cap is lower |
| the client no longer goes through `globalThis.fetch` | cancel-offer 1 | **test outdated** (stub never called); needs a local server instead |
| 1 bad answer of 18752 under load (p99 445 ms) | signature-hammer 1 | load-dependent; which answer is not recorded, so a wrong answer is not excluded. Run again on a quiet machine, have `client.ts` record it |
| `/usr/bin/openssl` is LibreSSL 3.3.6 and cannot read the Ed25519 key | identity 1 | environment: the oracle needs OpenSSL 3 |
| a child `bun` exceeds its spawn timeout | bounded 1 | not diagnosed |

## Signature hammer and upload policy (22.12., later)

- The old hammer sent only validly signed requests; "bad" was a wrong status, a thrown request or a failed health check, never a 200. The one bad answer was a refusal/miss or a broken connection.
- New rounds after the last classification fix (three runs, under load, with identity rotation and retirement): 340,343 legitimate requests, 98,448 requests that must be refused (11 kinds): none accepted, no refused write stored, no wrong status or body; 3 `connect ECONNRESET` on PUT. Earlier rounds saw 10 more. A full listen backlog is the likely reason (inference, not measured).
- `hammer-until.ts` was ended four times by a SIGTERM from outside the process (its own `process.kill` wrapper logged nothing); sender unknown. The "hang" reported earlier did not happen: that task ended 8 s after its last line.
- The signature-hammer test asserts zero bad answers and therefore can fail under load on a connection reset.
- Upload policy: `ports/upload-policy/` (check by default, `--apply`); Rust not compiled.
- Red before any of this: `📈️metrics/📇️catalogue/🧪️tests/🗜️runtime` (2 cases), the compact catalogue still holds `host.images.attached`, the authored one does not.
