# 🗒️ Open questions for 1 January 2027

From `fast-landings`, 31 December 2026, about 21:47. Not for the night.

**Which `bun test` files of the light line can run on a worker inside the fence instead of on the hub?**

- a) Can a carried test run a single `bun test` file, or only Rust suites (`--action=test --suites`)?
- b) What must the source folder hold: the whole tree with `node_modules`, or only what the test imports? How large may it be?
- c) What does the fence forbid that such tests use (child processes, a local port, a temporary folder outside)?
- d) Does the result come back per case, with the text of a failure?

`fast-landings` puts together which files take longest.

**Rule since 31 December, 21:45:** nothing heavy of our own begins on the hub while its five-minute load is above 24 (`hub-calm.py wait` in `FAST-LANDINGS-AND-TESTS`, limit in `~/.local/share/semio/hub-load-limit`). Carried jobs count only with what they cost on the hub.

**Next block:** behind the gate; repeat its would-promote; the yes for g1-m08's texts e507144b and 73772389 is still missing.

## 🪢 A service that holds memory while it asks for more

Read on g1-m07, 31 December 2026, 22:02, from its published `waiters.json` and `grants.json`:

- `stage:catalog` (interactive) waited 4,423 s for 1,792 MB and held a grant of 474 MB. That this grant is the `interactive-service` of 474 MB and 5,720 s is inferred from the equal number.
- Grantable was 0 MB; behind it a `cargo` request of 2,968 MB waited 7,647 s.
- The same labels (`stage:catalog`, `stage:generated`) waited for hours on several Macs this afternoon.

To do: a stage of its own in the memory queue. A service books what its start needs at once, or gives back what it holds before it waits. `worker-readiness` reviews it. First prove the knot from the queue's code, not only from the numbers.

Also to do: the two test targets of `semio-framework-job` need `required-features = ["testkit"]`, and `cargo carried` has no way to name features, so a green `--tests` leaves such targets out unseen.

## 🩹 First run of the cure for forgotten files (for `change-sets`)

**Start nothing before `change-sets` sends the sum of its version with the tests only.** Not part of the program for g1-m14, which stays 035877a8….

- Source: `speed-keys-2-new-folder` with `sync-keeps-waiting-files-2-stage` over it (3ec9584c4a641fec…, 7 files)
- Run 1, tests without the cure: a, b, c, e expected red, d green
- Run 2, with the cure: all five green, then the 284 and the short tests again
- `semio-framework-replica-engine`, `--suites=scenarios` ("running 4 tests"): a `a_store_that_refuses_files_holds_up_only_those`, b `a_file_that_vanishes_while_the_pass_runs_holds_up_no_other`, c `a_file_that_cannot_be_read_is_retried_with_pauses_and_holds_up_no_other`, d `a_pass_that_dies_in_the_middle_sends_every_file_once_after_a_restart`
- `semio-framework-replica-daemon`, `--lib` ("running 1 test"): e `a_failed_publish_pass_keeps_its_paths_waiting`
- Every scenarios job needs its own comment line in `⚙️engine/🧪️tests/🦀️.rs` until `a-lane-keeps-its-own-test-folder-stage` is live, and `🐍️.py` with its neighbours from live
- g1-m22 only between two lends (`between-lends.sh`), sync read before and after

## 🏷️ `lent` is said of two different things

The published `grants.json` shows `priority: "lent"` both for work another machine lent out (`operation: remote-execution`) and for a program of the machine itself that never booked memory (`operation: unadmitted-run`, written down by its guard in the lowest class). On 31 December, 23:37, that led to a false alarm for g1-m03. To do: the published view and `repo capacity status` name the second kind `unbooked`, in both languages; the class in the ledger stays.

## 🌱️ Growth of a lent job

- Native stage for the second build of the sync (point 10 of `second-build-of-the-sync.md` of `change-sets`), on the base of `speed-keys-2-new-folder`; see `why-a-lent-job-cannot-grow-2026-12-31.md`.
- Trial of the TypeScript way on one Mac with one real job.

## 📦️ What a carried job with an artifact tool should bring back

- The components it built as well, not only the tool's files (`👷️worker/🟦️.ts`, `tool.files()` instead of the `.wasm` files). `play` needs it for one component only at present.
- The files of finished components also when the job is cancelled or runs out of time; today they are lost.

## ⏫️ An offloaded command has 120 s for its upload, whatever its size

`🚀️offload/🧰️command/🧬️schema/🔣️.json:233` (`timeouts.uploadMilliseconds`). On 1 January, about 00:20, 138.6 MB did not get through from the busy hub in that time: "infrastructure: upload". The step then falls back to the asking machine, so on the hub. `play`'s own passes send every core of 137 to 194 MB this way. To do: the limit grows with the bytes to send (a least rate instead of a fixed time), a case for a small and a large input. Found by `play`; for the one run it passes `ports.uploadMilliseconds`.

Second try of the same file with 15 minutes for the whole upload: "Content store unreachable … The operation timed out". The store's log (`build-cache.log`, 23:20 to 23:30 UTC) shows one write per minute ending at 49 to 50 s and refused, while all others stayed below 0.5 s at p99. So one large write is cut at about 50 s. To do: find which side cuts it; send large inputs of commands in pieces, as results come back; a case with 150 MB at 2 MB/s.
