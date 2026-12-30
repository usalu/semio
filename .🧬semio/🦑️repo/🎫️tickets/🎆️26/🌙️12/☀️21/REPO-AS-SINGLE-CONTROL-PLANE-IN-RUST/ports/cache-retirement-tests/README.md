# cache-retirement-tests (step F; tests only)

Deletes nothing. `sh apply.sh` checks, `sh apply.sh --apply` applies. Apply before `fixed-host-port`.

`💾️cache/🧹️retirement/🧪️tests` had outdated expectations: the darwin mapping identity lives in `🧹️cleanup/🎛️command`
(four writers, one passes a `binding` variable); the staged receipt reader is async, takes a control and checks `dev` and
`ino`; the funded writer law runs in its own child process, because one process receives its birth only once.

Run on a clone of live with own workspace links: 60/60.
