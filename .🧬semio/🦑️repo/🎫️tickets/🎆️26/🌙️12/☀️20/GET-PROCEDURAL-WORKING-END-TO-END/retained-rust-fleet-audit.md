# Retained Rust fleet audit

The dedicated retained Rust transport client exists under `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🦀️test-rust/📸️retained/🚚️transport/🔌️client.ts`, but a live library TypeScript scan found its submit function referenced only by its unit test and own definition (`20261220T152159543Z-11487-ldoeqt`). Generic fleet remote-operation policy excludes the `test-rust` dedicated token. No supported production CLI submission ingress was established; a hand-built signed request would not be an authorized substitute.

The worker checks registered identity, signed request and exact replica cut, then requires an already physical retained checkout under its own snapshot base (`👷️worker/🪪️original.ts:51–64`). The action transports the signed request; this source does not establish automatic transport of the retained source tree. Fleet readiness around 15:22 UTC reported g1-m17 ready but readiness alone does not establish it holds the specific current retained checkout. Thus no test was dispatched and no remote verdict is claimed. Evidence `20261220T152150019Z-11288-qp4h6c`.

## Test-file fleet route

Correction: `repo test-file --remote-only` is a supported separate route for Rust test files. Dry run `20261220T170302975Z-52203-o9vdfa` maps the Hub boot-deadline file to the native `semio-hub-procedural` integration target `boot_deadline`. Worker code checks implementation readiness, replica cut coverage and exact requested test-file digest before running its normal `repo test-file --json`; remote-only requires a verified result. These checks do not by themselves establish byte identity of the complete Cargo closure.

At the parent request, run `20261220T170350569Z-59351-6f9wsx` was started for that file. Its front door captured consistent local source snapshot `0fdfc71e0ab5`; it then queued a 2,048 MB local implementation promotion before remote placement. No remote verdict was available at this observation.

The boot-deadline remote-only run `20261220T170350569Z-59351-6f9wsx` exited 1 with `no-idle-machine`; neither local nor remote test executed. Its source snapshot was `0fdfc71e0ab5`; this is an infrastructure refusal, not a test failure. During entry promotion, an independent incomplete reset-maintenance cohort was also reported.

## Reset-maintenance cohort

Live `♻️reset/📜️script.ts` imports five missing maintenance exports: `retireRepositoryProductLaneIfQuiescentV1`, `recoverRepositoryRustPassStorageV1`, `relayoutRepositoryPartitionIfQuiescentV1`, `reclaimRepositoryRustImageWithWaitV1`, and `regrowElasticImageOutcomeV1`. The sixth imported function exists. Provider SHA `44ae28d7840f02db613bf9f193d2ee3e99652527103e8bb7e6b7d6d8e62589b7` itself calls the undefined relayout function at line 127. m03, m04, m16 and m18 have that same provider; m03/m04 have an older 3,007-byte reset script SHA `2bc0ea117f11baa83addf011563cbe69ea2b0bff453ef530d503b80842f8294e`, whereas m16 matches the 14,868-byte live script SHA `a76b4829115caeb312583b7a13c972ba067d699d38e40b10fd80004202c6fe89`. Peer payload hashes verified in `20261220T170833871Z-67516-922v8n`. No complete newer provider was established; replacing newer script with old peer would discard the newer operations. No production edit was made.

Authored-history follow-up: commit `1495e8afd44e` removed the prior reset maintenance cohort. Its parent provider exported three of the five missing functions—product-lane retirement, partition relayout, and Rust image reclaim with wait—but not the two other current imports (`20261220T170938781Z-69818-9qp927`, `20261220T170945234Z-70023-92pi4g`). It also removed supporting owners and tests, so restoring isolated destructive functions is not proven safe. A bounded `.cache/f/lost/*/.lost.json` metadata scan found no reset-maintenance lost record (`20261220T171005389Z-70652-zvoe4j`); peer m18 also had the same reduced provider. The current dangling internal relayout use and expanded reset script require the owning cohort to reconcile with current authored source.

## Named fleet test-file attempt

The parent launched directed `repo --tool=semio fleet run --on=g1-m11 --platform=darwin-arm64 --seconds=3600 test-file --json -- ...` as `20261220T171145268Z-74515-126bp2`. It ended exit 2 before dispatch: m11 was excluded by cooling and no worker was eligible (`20261220T171159451Z-74965-op56dz`). No test result or receipt exists.

Named test-file uses generic remote-operation custody: worker checks named setup/capability, submitter replica cut and any declared pins; the requester validates result rows cover exactly the requested files, all passed and none unverified (`20261220T171218306Z-75666-5lz7zq`, `20261220T171238133Z-76245-sb237a`). A separate native-source evidence request is constrained to one file and explicitly requests snapshot terminal evidence; an ordinary grouped request does not alone establish full Cargo closure byte identity. No duplicate call was submitted.

The documented direct fleet front door has no native-source flag. `runFleetRunCliV1` reads `SEMIO_FLEET_NATIVE_SOURCE` only for `SEMIO_FLEET_RUN_WIRE=1`, validates the closed internal request and refuses it otherwise (`20261220T171307612Z-77274-cctx8g`); scoped production TS and Rust source scans found no supported producer setting that variable (`20261220T171313957Z-77454-g3nwpi`). Do not handcraft an internal wire request. Neither the automatic offer nor the directed offer executed a test in these attempts.


## Directed composition test-file candidate

The public allowed operation is test-file with capability test, declared default 3072 MB and 1800 seconds, and up to 64 paths (operations/🔣️catalog.json). A grouped named candidate, not submitted, is:

    repo --tool=semio fleet run --on=g1-m16 --platform=darwin-arm64 --seconds=3600 test-file --json -- '✏️s/🧑‍💻dev/🧩️composition/🧪️tests/🖼️generation2d-mounted-viewer/🦀️.rs' '✏️s/🧑‍💻dev/🧩️composition/🧪️tests/🖼️generation2d-example-export/🦀️.rs' '✏️s/🧑‍💻dev/🧩️composition/🧪️tests/🧩️generation3d-example-geometry/🦀️.rs'

The requester uses a signed operation and current submitter replica cut; the worker checks its identity/readiness and cut coverage, executes its normal test-file owner, and requester checks complete verified result rows. The direct grouped request does not prove complete Cargo-closure byte identity and the public front door does not expose nativeSource; that special proof is limited to one file and internal wire and must not be forged. Generic fleet run cannot invoke the ticket script as an arbitrary command. Current m16 ready.json states repo-mcp refresh is in progress with a 6744 MB peak and is waiting for installation; generic host headroom true does not prove its scheduler will accept this action. The prior m11 named action was declined by cooling despite generic readiness. No dispatch was made.

## Exact composition submission results

Submitted the three existing composition law files through the directed signed test operation. The scheduler checked the command and excluded g1-m16 for memory, reporting 907 MB available of the 3,072 MB demand. The second exact request let the scheduler choose any compatible Darwin ARM64 worker and disabled local fallback. Its readiness observation exceeded the 8,000 ms bound before placement. Neither attempt started a remote compiler or produced a test result (`20261221T003459915Z-25472-gmn6qj`, `20261221T003529959Z-26111-le30df`). Both local builds continued.

At 01:44 UTC g1-m11 reported both fresh readiness and scheduler registration, a change from the earlier missing registration, and the host report had 3 active operations across 10 slots. The directed original three-file law request then returned `queue-timeout` under the signed scheduler. No remote test ran. g1-m16 had a fresh host heartbeat and a stale readiness record. The local Wasm compiler continued (`20261221T014442373Z-45871-z1dbt4`).

At 02:13 UTC the directed m11 composition law request again refused before execution, reporting 517 MB against a 3,072 MB demand. The unrestricted signed selection then attempted three workers that the coordinator had seen with headroom, but each was absent from authenticated current readiness at dispatch. No remote native tests ran (`20261221T021342384Z-99313-3qv80i`, `20261221T021438474Z-921-yvx1rx`).
