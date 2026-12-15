# Lane pool: transient shortage waits, scheduler hands its grant to `repo cargo`

## 1. Lane pool (`poolRefused`, exit 75)

Root cause: `plan_room` refused a new lane whenever `kept_bytes + wanted_bytes > capacity` or the volume lacked room, although running lanes release those bytes when they end.

Change (Rust, `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🛤️lanes/🦀️.rs`):

- New pure `room_verdict(wanted, kept, reclaimable, capacity, free) -> Verdict { Place, Wait, Refuse }`.
  - `Refuse` (permanent): `wanted > capacity`, or `wanted > free + kept + reclaimable` (the volume cannot hold it with every lane gone).
  - `Wait` (transient): fits alone, but `kept + wanted > capacity` or `wanted > free + reclaimable`.
  - `Place`: otherwise (also when `wanted == 0`).
- `Room.waiting`, `Made.waiting`: `plan_room` and `make_room` report the transient case and remove nothing.
- `acquire_pooled_lane_prepared`: on `waiting` it says `poolWaiting` once (bilingual, names the holders through `lane_holders`), releases the catalog claim, and polls with the existing backoff, holding nothing and honouring `cancelled`, exactly like the live maximum. `poolRefused` (an `Err`, exit 75) now only means "can never fit".
- Schema `🧬️schema/🔣️.json`: new message `poolWaiting` (en + de, same placeholders; the generic bilingual test covers it).

TypeScript twin: `lanePoolVerdictV1` in `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/📍️placement/🟦️.ts`. TS has no pool-refusal code of its own (`ensureLaneImageV1` already waits on `refused` via `laneBirthVerdictV1`), so the twin is the pure verdict over the same vectors.

Tests and fixtures:

- Fixture `…/🛤️lanes/🧪️tests/🧫️fixtures/🧱️room.json`: every `room` vector gained `waiting`; the old "refuse" vector for running lanes became a `waiting` vector; new vectors: transient wait (the 11701 MiB / 16573 MiB / 16588 MiB case), permanent refuse (larger than the image), permanent refuse (volume), volume wait, place; new `verdict` table (place, wait, refuse).
- Rust `…/🛤️lanes/🧪️tests/🏊️pool/🦀️.rs`: `room_of` compares `waiting`; new `a_lane_that_fits_alone_waits_for_running_lanes_and_one_that_never_fits_is_refused`; the child test `child_a_lane_that_fits_alone_waits_for_the_running_lane_and_one_that_never_fits_is_refused` runs a real pool: refusal when the image is too small, a waiting thread that holds nothing and says `poolWaiting`, then placement after the running lane is released.
- TS `…/📍️placement/🧪️tests/🚦️verdict/🟦️.ts`: verdict equals the fixture and the Python oracle (2 pass).
- Independent oracle: `lane-pool-verdict-oracle.py` (this folder), checks the `verdict` table and re-derives the verdict of every `room` vector: 7 verdict rows, 20 room rows, 0 mismatches.

## 2. `repo scheduler run -- repo cargo ...` failed with "carries no capacity grant"

Root cause: `repo scheduler run` (TypeScript, `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗓️scheduler/⌨️command/🟦️.ts`) set only `SEMIO_SCHEDULED_JOB` in the child environment. Native `repo cargo` (`🌡️host-capacity/⌨️command/🏃️run/🦀️.rs`, `tool_admission`) denies `inheritWithoutGrant` when that variable is set without `SEMIO_HOST_CAPACITY_GRANT`. The scheduler run command is TypeScript only (the Rust scheduler handles status/cancel), so there is no Rust twin of the spawn.

Change: a command whose executable is `repo`/`repo.exe` and that inherits no grant runs inside the capacity gate (`createTestFileCapacityV1`, the same gate local test runs use): the grant environment (`SEMIO_HOST_CAPACITY_GRANT`, plan, marks) is merged into the child environment next to `SEMIO_SCHEDULED_JOB`, so `repo cargo` borrows the grant (`inherited::run`). Other commands run as before. Pure rule `scheduledGrantNeedV1`; port `capacity` for tests. The Rust check stays as is (a job without a grant must still refuse).

Tests: fixture `🗓️scheduler/🧪️tests/🧫️fixtures/grant-need.json`; oracle `scheduled-grant-need-oracle.py` (this folder, 6 rows, 0 mismatches); test in `🗓️scheduler/🧪️tests/🟦️.ts` asserts the vectors, the oracle, that a `repo cargo` job receives the grant and `SEMIO_SCHEDULED_JOB`, and that `sleep` does not (44 pass).

## 3. Test results

- Scheduler TS suite: 44 pass. Placement verdict TS suite: 2 pass.
- The placement suite `📍️placement/🧪️tests/🟦️.ts` fails to load for a reason outside this work: `laneAsidePathV1` is not exported by `🧩️image/🟦️.ts` (another agent's edit in progress).
- Rust tests are NOT run: the installed `repo` is prebuilt and still has the old pool, and `repo cargo` was refused with exit 75 (and the scheduler-wrapped run likewise, now with "needs about 16594 MiB ... the image holds 16588 MiB", which is a real `wanted > capacity` refusal: the largest lane flavour is 6 MiB larger than the image; enlarge the image or shrink the flavour). Direct `cargo` is blocked by the repository ingress guard. The Rust code was reviewed by hand only; compile and run `repo cargo --store=shared --configuration=prototype -- test --locked -p semio-framework-repo-cargo-lanes` after the rebuild below.

## 4. How the `repo` binary is rebuilt (not done here)

`~/.local/share/semio/repo/current.json` points the active generation (`g/<sha256>/repo`) at the release build `.🧬semio/🦑️repo/⚡️cache/🗃️bin/release/repo/repo`. The installed `repo` self-reinstalls when its contract or schema version differs from the checkout (`reinstall.log`, `reinstall.lock`, `SEMIO_REPO_SELF_REINSTALL=off` disables it), through the managed install pipeline (`repo run repo-mcp:install`, described in `RASTER-PLUGIN-END-TO-END/repo-install-ownership-refusal-2026-12-09.md`; `repo setup native`, `repo tools setup`). Each install stages a new generation directory and switches `current.json`/the dispatcher atomically. The last self-reinstall failed (`Undeclared original Repo build selection`). The fix is live for everyone once that pipeline is run by the owner of the install, not by an agent mid-flight.
