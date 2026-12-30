# Upload policy of the fleet cache: a refused machine stops, an outage pauses

Apply: `python3 -I apply.py` checks and writes nothing; `python3 -I apply.py --apply` writes all 72 hunks in 22 files or none. A file that moved on since 22.12. 18:29 is reported as a conflict.

## Rule

- Refusal (401/403): the first one opens a 15 s window, one probe confirms, the second one holds until the registration or the machine record changes. While held: nothing new is spooled, the uploader drops its jobs, counts `upload-denied`, says so once (en/de) and ends.
- Outage: pauses double up to the maximum backoff; the next success clears them.
- Both show in `repo fleet status` (en/de): state, attempts, seconds to the next retry.
- The refused spool is bounded (8 GiB of pins, 6 h age, 1024 offers); jobs are not rewritten.

- A gate file that cannot be written is reported once per uploader process and cache root (en/de, a `remote-skip` event of the uploader lane).

## Cases (`📤️uploader/🚧️gate/🧪️tests/🟦️.ts`)

- "a write refused with 401 or 403 keeps the next attempt waiting for the time the schema declares; the second refusal holds"
- "a gate file that cannot be written is reported in every language"

## Running processes

The uploader runs from the checkout: the next uploader process loads the applied sources, no install; one already running keeps the old code until it ends (900 s idle, or earlier when the credential changes).

## Limits

- A 403 on a read alone (a peer outside the allowed network) does not close the gate; the first refused write does.

## Open

- Rust (4 files of the fleet status) is parsed by rustfmt only, **not compiled**.
- A machine re-admitted on the server without any local change is not noticed by the client. `repo fleet` enrolment rewrites the registration, which releases the hold.
- Changed expectations: the gate test expects the confirmed refusal to hold (the growing refusal backoff and `deniedMaximumBackoffMilliseconds` are gone); the uploader test of a job put off while the credential is refused now asserts an unchanged job file, because the gate test requires an untouched queue.
