# Lane RST (12/11 Midday): post-restart faults m10, m14, m03, m08

## Finding that explains three of four
`g1-m08`, `g1-m10`, `g1-m14` (and m02 m11 m12 m15 m16 m18) are still RETIRED by g1-server (`origins/<o>/retired.json`: m08 08:25, m14 09:14, m10 Dec 10 07:11, reason "stale-base-write ... paused until it runs the stale-base guard (publish level 2)"). Effects, all visible in the store:
- `sidecars.json` of m08/m14: gate `parked:true`, build-agent `waiting` pid none (m03, not retired: `parked:false`, build-agent running). m10 `sidecars.json` last written 10:47.
- `ready.json` of m08 (10:55), m10 (10:47), m14 (10:53) were NOT rewritten after the 14:05 restart. Every "still blocked" message of restart-watch-1211.md for these three is a PRE-restart record (fleet status: "record 3.8 h"), not a post-restart failure.
- Before REP's fix a retired daemon skipped APPLY (REP 13:25/13:40; install pending), so these checkouts are frozen/torn: attest `queue.incoming` m08 625704, m10 492559, m14 82554 (m03 157156). WRK's fixes landed after they stopped applying (verifier `verification/🟨️.mjs` mtime 13:02, retirement of m14 09:14).

## m14 "registry handoff refused"
WRK's fix (`registryHandoffRefusedV1` at verification/🟨️.mjs:225, rebuild at :242) is in the g1-server tree but NOT on m14 (replica lag by retirement, see above). No other raise path found: the refusal text in `ready-log-native-failed.txt` (10:39) is printed right after "Reusing the verified native repository command", the exact path WRK patched. Not a code gap; needs the REP install plus un-retirement.

## m03 "loop-failed" (real code bug, fixed)
WRK's stderr suffix exposed it (m03 got that code): `Repository tool dispatch exited with 1: Strict inherited partition admission required` (ready-log-repo-mcp-failed.txt 14:32).
Cause: the install runs inside `repo run repo-mcp:install` under a sealed door and inherits `SEMIO_SEALED_PARTITION_PIN/ROOT/DIGEST` and `SEMIO_SEALED_DOOR_DIGEST`. `probeNativeRepoToolDispatchV1` starts the freshly built (or PATH) `repo` with that environment; that is another implementation than the pinned door, so the trampoline (`sealed/🚦️trampoline/🟦️.ts:117`, token without a valid group) refuses. It passed on the server only because WRK ran it from a plain shell. Same class as GPW's graph-service finding.
Fix: `installation/🟦️.ts` probe now starts with `replacementEnvironmentV1(environment)` (schema-driven `replacementUnset` list of the reexec policy, no new constant). Test added in `installation/🧪️tests/🟦️.ts` (pin/door vars stripped, `KEEP` kept, both TypeScript and esbuild compile of the real function).
Verified: `repo test-file installation/🧪️tests/🟦️.ts`: 11 pass, 0 fail (foreground).
Not done: `run(source,["--help"])` and the `nativeProbe` (`replica --help`) also inherit the pin; they do not reach the trampoline (help/replica are native), so left unchanged.

## m10 "repo install failed (exit 1)"
Underlying error in the last readable log (10:45, pre-restart): `EACCES: permission denied, lstat '.../🧰️framework/🔨️modules/◻️2d/📦️packages/🦀️rust/Cargo.toml'` from `📁️filesystem/🧾️observation/🔁️churn/📸️snapshot/🟦️.ts:34` (a different Cargo.toml per attempt: first 🖼️canvas, then ◻️2d). Plus `green generation b02baf0d1091 rejected: payload not restorable`. No post-restart log exists (ready sidecar parked/not writing). Moving file path per attempt points to a transient, not a fixed permission (a file under replica rewrite or macOS consent for the launchd-parented process under ~/Documents). Not reproducible from the server; the post-restart cause is unobservable until m10 writes a ready record again. WRK already made EACCES a `sourceTransientPatterns` entry. No further code change justified.

## m08 memory wait (not code)
Record is 10:55 (pre-restart; m08 is retired/parked). Numbers in `memory.json`: total 16384 MB, available 3244, swap used 13718 (swap volume free 2857), compressed 7015, foreign 8893 MB in 426 processes (ChatGPT 2557, fseventsd 2575), grants 5 = 2312 MB vs 9 subjects = 1952 MB.
- Floor 3276 MB = 20% of 16 GB (`hostFloorMegabytesV1`, cap 4096): sane; the same policy gives 4096 on the 32 GB server.
- Spare -1804 MB = available 3244 - floor 3276 - pressure charge for compressed/swapped pages (~1.77 GB). The host is genuinely below its floor before any ask; the 2925 MB ask is the learned need of run-many.
- No leaked reservations: grants exceed live subjects by ~360 MB only.
Cause is foreign memory pressure on a 16 GB machine (swap nearly full). Operational: quit ChatGPT, restart fseventsd/reboot m08; code change would only weaken the floor. Repo-side nit: a grow request waiting >3000 s on a host that cannot reach the floor without foreign relief could surface a clearer "foreign memory" refusal; left as is.
Also seen on m08 (09:55, pre-restart): `undefined is not an object (evaluating 'child of rules.bulkyChildren')`: the schema json on m08 lacked `bulkyChildren` while the TS was newer (torn tree). The schema now has the key; torn tree again.

## Needed (coordinator)
1. INSTALL REQUEST (RST): none for my fix (TS, rides the replicated tree). The REP install (replica TS + daemon Rust: retired daemons apply) is what unblocks m08/m10/m14.
2. After it lands: consider `bun sw-retire.ts <origin> undo` for m08, m10, m14 (all attest publishCode 2, code 5b809c526004, live), plus m02 m15 m16 m18 (publishCode 2). m11 attests no publishCode (old code), m12 attest 8.6 h old: keep retired.

## Not verified
Live state of m08/m10/m14 after the restart (no readable post-restart logs; sshd refused from here, not pursued).
