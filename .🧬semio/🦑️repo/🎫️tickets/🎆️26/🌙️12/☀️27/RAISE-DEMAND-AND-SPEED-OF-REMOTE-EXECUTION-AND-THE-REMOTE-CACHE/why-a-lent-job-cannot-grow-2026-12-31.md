# 🌱️ Why a lent job cannot grow

31 December 2026, 23:35 to 23:45, on the hub, in a private ledger directory. Tool: `growth-of-a-lent-job/grow.ts`.

## The refused row

The grant of the lent job itself (`operation: remote-execution`, `priority: lent`), as the TypeScript agent writes it with `tryHoldHostCapacityV1`. When a unit needs more than the grant, `repo cargo` starts `repo --hold-capacity-growth-v1 <id> <extra> <floor>`, and that borrows from the job's grant (`BorrowedAdmission::open`). It refuses, in this order:

1. `📜️receipt/🤝️borrow/🦀️.rs:99`: the row has no `revision` → `Admission(Ledger(Kind(InvalidData)))`, the text of g1-m22 at 23:27 and of 15:32
2. line 101: the row has a `rebuildScope` that is not the fixed native one → refusal with a clear text

## Measured

Installed `repo` of the hub (22 December, 08:12), extra 16 MB:

| Row | Answer |
|---|---|
| as the agent writes it | exit 2, `InvalidData` (backtrace: `receipt::field` ← `BorrowedAdmission::open`) |
| `revision: 1` added | exit 2, "owns a rebuild scope that is not the fixed native scope" |
| `rebuildScope` removed | exit 2, `InvalidData` |
| both | exit 0, 16 MB booked |
| as it is, but the worker is started without the parent grant in its environment | exit 0, 16 MB booked |

Schema of `Grant`, `Waiter`, `Request`: no field added since 21 December, so an unknown field is not the reason.

Not measured: a ledger taken from g1-m22 itself (closed on purpose), and a whole `repo cargo` under a changed row (the hub lacks the pinned runtime for a native start).

## The two twins disagree

The TypeScript side (`🌱️growth-worker/🟦️.ts`, `independentEnvironment`) looks at the parent first and leaves it out of the environment when it cannot be borrowed; the growth is then booked by itself. The native side (`🦀️cargo/🛤️native/🌱️growth/🛤️port/🦀️.rs`, `Native::from_environment`) always hands the parent on.

## Ways to mend

- **Native, for the next release (the right one):** `Native::from_environment` leaves the parent out when `borrowable_parent` says no or the row has no `revision`, as its twin does. One corpus for both: `📜️receipt/🤝️borrow/🧪️tests/borrowable-parent.json`, with a new case "row of a lent job, without revision". The TypeScript twin should ask for `revision` too.
- **TypeScript only, a trial first:** the agent writes `revision: 1` and no `rebuildScope`. Then growth succeeds, but the whole `repo cargo` takes another way as well: `parent_of` reads such a row as `Fenced` and borrows instead of using the carried plan (`🏃️run/🦀️.rs:143`). A graph rebuild inside a lent job would lose its scope. Read, not tried; needs one Mac and one real job before it may go anywhere else.
- **Without any change:** the job asks for the size of its largest step from the start. Works today, only where that much is free.

## The native stage, 1 January 2027

`a-lent-unit-can-grow-natively-stage`, c84854b0…, 10 files, base `speed-keys-2-new-folder`. Check with `--tests` on g1-m22, 01:08, 60 s:

- All four libraries compile: `semio-framework-capacity-ledger`, `semio-framework-repo-cargo-growth`, `semio-framework-capacity-growth-client`, `semio-framework-repo-cargo-broker`.
- Unit tests of the ledger do not compile: `revise_waiter` (`🎫️gate/🧪️tests/🦀️.rs:711-717`) exists neither in the frozen source nor on live. Not from the stage.
- Unit tests of the growth crate do not compile: "type annotations needed" in `🌱️growth/🔐️pending/🧪️tests/🦀️.rs:88, 108, 109` (`released.parse().unwrap()` against several `PartialEq` of `usize`). `growth-native-baseline` (the same source without the stage, g1-m07, 01:15) shows exactly the same errors, so they are not from the stage. The mend is `parse::<usize>()`. Both test files have to be mended before the stage's own tests can run.

## The native stage is through its tests, 2 January 2027, 02:50

`a-lent-unit-can-grow-natively-stage`, 433e7ca30268793c281bc114b3ca487b854115ee8bc5994f70bca65b57aebe51, 12 files. Both old test files are mended: the ledger test now uses `set_waiter_unreachable_since`, which had taken the place of `revise_waiter`; the growth test says `parse::<usize>()`.

**Library tests of the four crates on g1-m10, with the stage and without it, from the same copy of live:**

| | Green | Red |
|---|---|---|
| with the stage | 123 | 25 |
| without it | 121 | the same 25 |

- The two more are the stage's own tests in the growth crate: a launch books beside its grant unless the row cannot be borrowed; the worker gets no such parent and its plain booking is attested. The corpus of borrowable parents is green too.
- Of the 25, 20 are refused by the fence (own sockets, process table): not run. One more (`growth_port_requires_the_exact_owned_wrapper_birth`) fails on "the current Cargo process"; whether the fence does it is not known.
- Four are old and not ours: `the_embedded_admission_subset_equals_the_full_schema`, `the_growth_policy_and_texts_equal_the_admission_schema` (`toleranceBasisPoints` missing in the native schema), `the_host_facts_follow_the_capacity_policy` (floor 1,638 MB in the program, 1,536 in the test), `cold_bootstrap_and_lost_telemetry_follow_the_publication_sequence`.

**Not run:** the TypeScript test (waits in the light line), the whole program with the stage, a real lent job that grows. The fault itself was seen again on 2 January at 01:27: 24 requests to grow, 24 times `Ledger(InvalidData)`.

**Arrival:** no record and no format changes, so files and program may come in either order. The root lock on live lacks five lines of others; a build with `--locked` needs those first.
