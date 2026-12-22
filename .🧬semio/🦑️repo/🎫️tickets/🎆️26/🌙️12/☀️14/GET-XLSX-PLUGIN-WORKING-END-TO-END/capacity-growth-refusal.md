# 🌱️ Why every grant growth of the XLSX build is refused

## Cause
`repo cargo` builds its memory broker once, on the first admission, and keeps it for every run-again after an `admission-tempfail`. Each run is admitted anew (new grant id from `identifiers()` in `🏗️build/🌡️host-capacity/⌨️command/🏃️run/🦀️.rs`, `tool_admission`), but the broker keeps both values of the first admission:

- the growth wiring (`Native::from_environment`, parent id): every ask names the retired grant, so `BorrowedAdmission::open` answers "not in the ledger";
- the memory allowance (`Config.parent_allowance_bytes`): units are admitted against the first grant, not the one held now.

Code: `🛤️session/🛡️scheduler/🦀️.rs` (`if broker.is_none() { start }`, nothing otherwise), reached again through `Launch::attach` on every round of `drive_with_owned`. The owned supplemental port (`owned_port: OnceLock`) has the same defect.

## Evidence
- `laws-core.log`: one `memory broker budget` line (115) for five admissions; runs again at 44901, 88223, 132721, 227726.
- Line 132762: run 3 admitted with 1663 MB. Lines 227417/227493 then say "its memory grant is 3085 MB" (the first admission, line 114).
- The broker socket `semio-cargo-19618-…/broker.sock` dates from the first admission (11:54) while the cargo child of 13:48 carries grant `becfc470…`.
- Reproduced with the installed binary (13:07): inside `repo capacity run --memory=128`, `repo --hold-capacity-growth-v1` books 64 MB with the live grant id and prints exactly the logged refusal with an id that is not in the ledger.
- Ledger rows, format marker (10) and schema were valid; the id itself was the only fault.

Consequence: after the first run-again a unit above the first grant (`xlsx_base_calculation`, 3579 MB > 3085 MB) can never be admitted; the build repeats forever.

## Workaround (no code change, gate stays on)
Nest the build under one outer grant. Its id and size stay the same across all runs, and the inner `repo cargo` borrows it:

    SEMIO_LANGUAGE=en repo capacity run --memory=3072 -- sh <ticket>/xlsx-laws-pinned.sh core <stage> <overlay> <cargo test arguments…>

- The running launch has to be cancelled by its owner first; finished units are kept.
- `--memory` is exact and is not reduced, so it may queue. `--memory=2112` queues less; larger units then ask growth beside a live parent.
- Verified: growth booking beside a live `capacity run` grant. Not verified: a whole nested Cargo build.
- Merely restarting without the outer grant also works until the next run-again.
- `SEMIO_UNIT_CACHE=off` does not help: the scheduler wrapper has the same 120 s bound.

## Fix (staged, not landed)
Stage: `/private/tmp/claude-501/s/738254330466/scratchpad/growth-fix` (8 files).

- `scheduler::prepare` renews a retained broker.
- `Broker::regrant` replaces the allowance, growth wiring and owned port.
- `Account` keeps books per grant; a booking of a retired grant cannot shrink the live one (`Grown::unbook`).
- Laws: `regrants` vectors in `🌱️growth/🧪️tests/🧫️fixtures/🔣️.json`, `a_run_admitted_again_grows_its_own_grant_and_never_the_retired_one`, the Python oracle `🐍️regrant-oracle.py`, and `renew` columns in `scheduler.tsv`.

## Checked and not checked
- Python oracle equals the vectors; the staged Rust files parse (`rustfmt`).
- Not compiled and no Rust law run (no Cargo allowed). The laws cannot fail-then-pass observably yet: before the fix they do not compile (`regrant`, `renew` are missing).
- The TypeScript twin of the session was not audited for the same defect.
- Landing starts the tooling rebuild: land after the XLSX build, with `repo land <stage>`.

## Follow-up worth a change of its own
The growth client retries an unknown parent every 5 s for the whole wait (about 24 identical refusals per ask); a retired parent is permanent and should end the ask at once.
