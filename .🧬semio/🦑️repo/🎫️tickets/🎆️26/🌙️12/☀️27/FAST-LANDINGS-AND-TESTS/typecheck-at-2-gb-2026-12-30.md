# 🧮️ A stage type check at about 2 GB, and requests that can never be admitted (g1-server-3797)

30 December. "Measured" comes from a record; "read" from the code only; "inferred" is a conclusion; "not run" is a result. No new compiler run was made for part A.

## A. What the check books now

| What | Value | Source |
|---|---|---|
| The 7,225 MB of the blocker (06:51) | 5,780 x 1.25 = 7,225: the learned peak of the old 5.9.3 class `gate-typecheck` (sample of 29 December 00:38) | measured: `~/Library/Caches/semio/host-capacity/estimates.json`, policy `marginBasisPoints` 2500 |
| Now, selection past the measured range (`typecheck-loaded-beyond`, one class for all) | max of the kept peaks x 1.25 = 2,963 x 1.25 = **3,704 MB** (never under `firstRunMegabytes` 3,192) | measured peaks, rule read (`🔷️native-program/🟦️.ts` `withNativeCapacityV1`) |
| Its real peaks on the hub today, 15:29 to 17:12 | 547, 2,644, 2,963, 2,842, 2,930, 1,987, 2,786 MB (tree of the booking holder) | measured, same file |
| Selection inside the range (library, up to 1,167 counted files) | 512 to 918 MB; 1,167 files peaked at 632 MB | read; lean-builds measured |
| GOMEMLIMIT | booking less 128 MB, at most 6,144: **3,576 MB** at 3,704 | read |
| Compiler threads | `--checkers 1` already | read |
| Parts | 96 roots each, run one after the other, one booking | read |

Why 3,704: the class keeps its largest peak (up to 16 samples, no decay), and most stage checks take their importers along and so fall past the range (read: `typecheckNativeLoadedV1`; 423 files form one circle, each loading about 3,800, lean-builds' design page).

## Can it run at about 2 GB?

**Not shown.** No record measures a whole selection under a GOMEMLIMIT near 2 GB.

- Splitting into more parts does not lower the peak below what one part loads: a part with one file of the circle loads about 3,800 files (inferred from the design page's figures).
- `--checkers` is already 1; more raise it (2,053 against 2,404 MB with 4; 27 December, old tree).
- GOMEMLIMIT is soft. A value near 2,048 may bring the peak to about 2.1 to 2.5 GB at more time, or the live set may be larger and the run only slower. Unknown. Two files with their imports needed more than 1,555 MB at 950 MiB (main session, 30 December).
- The peaks include the Bun process that holds the booking, while GOMEMLIMIT leaves it 128 MB (inferred; its share was not measured).
- Therefore **no stage for A**: a lower booking without the measurement would get runs ended by the guard.

The measurement that decides it (one queue entry; reads live's texts):

```
cd /Users/ueli/Documents/semio && T='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12' && python3 -I "$T/☀️17/SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE/hub-slot.py" fast-landings python3 -I "$T/☀️27/FAST-LANDINGS-AND-TESTS/bounded.py" --memory=4200 --minutes=40 -- python3 -I "$T/☀️27/FAST-LANDINGS-AND-TESTS/typecheck-peak-by-limit.py" a-request-with-one-size-is-refused-at-once-stage 3576 2048 1536
```

The script is parsed, not run. If the 2,048 rows stay under about 2.2 GB with the same verdicts, the stage is small: a ceiling for `heap.maximumMegabytes` of the native policy (a JSON file that native programs may embed: check with `stage-reach.py`) and a first-run figure that fits it.

### The two unlanded stages

Neither is the answer (read).
- `typecheck-stage-changed-files-only-stage`: leaves the importers out, so it books by the changed files alone. That helps a file outside the circle (median source loads 167 files); a changed file inside it still loads about 3,800. It never answers "passed".
- `typecheck-stage-importers-together-stage`: the core only, no command; it puts more files into one job, for the large machine.

The lever with a measured effect is lean-builds' declaration view (608 files and 191 MB instead of about 4,320 in their example), stopped because it hid an error.

## B. A request that can never be admitted

- **Rules that exist (read):** `hostRequestNeverFitsV1` and the decision's reason `never` refuse a declared minimum above what the machine can give; the type check refuses itself above total less floor (`capacity.never-fits`).
- **Gap (read, then shown red on live):** the gate reshapes a request first and lowers its declared minimum, so `never` is not reached. A request with one size only (nothing per job, minimum equal to the whole) was admitted below its need; the type check then refuses `capacity.short-grant` after it waited.
- On the hub: floor 4,096 MB, interactive reserve 8,192 MB, so the most one request is given is 20,480 MB (computed from the policy).
- **Why 3797 waited: the new rule would not have refused it.** 7,225 is below 20,480. The 0 to 1,006 MB were what was left beside other programs, which changes. For a request the gate may reshape there is no `memoryUnreachable` refusal: after 180 s it is admitted with what is possible (then refused short), and under 512 MB it waits on. One good sample restarts the 180 s; `room-must-hold-before-the-clock-stops-stage` repairs that.
- **Proposed next, not done:** do not reshape a one-size request at all; it then ends with `memoryUnreachable` after 180 s. It changes what test files and leases with one size get under pressure, so it is a decision of the gate's writer.

### Stage `a-request-with-one-size-is-refused-at-once-stage`

2 files (gate, new test `🧪️tests/🧱️one-size-request`), `after` `a-failed-measurement-counts-in-full-stage`, generator `one-size-stage.py`. No new text, no JSON value. `stage-reach.py`: clean (the gate is in the sync digest: no stop). `room-must-hold-before-the-clock-stops-stage` changes the same gate on the same base (a fork of the chain); its lines are elsewhere. Proof: `prove-one-size.sh`.

### Tests (measured, 30 December, 18:32 to 18:56)

| Run | Result |
|---|---|
| new test on live's gate | red, exit 1, by behaviour: the request of 9,832 MB was admitted with 9,831 MB instead of refused |
| new test on the gate chain plus the stage | green, exit 0, 1 of 1 |
| `one-size-neighbours.sh`: declared-minimum, unfittable-request, never-fits, gate, blockers, ancestors, refusals, one-size | exit 0, 70 pass, 1 skip, 0 fail |

A first version of the test used the pinned policy (no interactive reserve) and was red on both texts; it now uses the shipped policy.

**Not run:** type check of the stage; the Rust gate (not changed: `🚪️selection` has no such rule, read for `memoryNeverFits` only); `typecheck-peak-by-limit.py`; the gate tests outside the eight files.

Owed, after the chain: `repo --language=en stage typecheck a-request-with-one-size-is-refused-at-once-stage` through `hub-slot.py`, together with `a-failed-measurement-counts-in-full-stage` (it stands on that stage's text and cannot land before the chain).

Friction: `repo capacity status` ended with "report budget reached" after 10 s at a load of 67.

**Open, Rust twin:** `🎫️gate/🚪️selection/policy.rs` reshapes too and refuses only the hard floor (read); the stage changes TypeScript only, because Rust is a native input. It belongs to the next native release.
