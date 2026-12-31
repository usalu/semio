# 🎟️ Turns on workers (agreed with remote-exec, 31 December, about 15:30)
1. `contracts`: ONE test job, no check before it; may come at short notice between two longer jobs. Red: mend everything, send again, next short turn.
2. `window`: first the check with tests; when green a small test run of two crates (`screens`), which prints the 12 expected screens into its log and is red on purpose; the screens are read by hand and put into the stage; then the test run of all twelve. Reason: no sign was found that a carried test goes on after a failed crate. On g1-m10, after the cache proof, lean-builds, live-is-whole, change-sets.
- Nothing is uploaded before remote-exec names the turn (the hub's store drops entries early). remote-exec starts the job.
- At the call: `sh carry.sh <name> prepare`, compare the bases with live, upload with the line of `upload-line` (g1-m17 refuses after the upload), send digest and `sh carry.sh <name> test|check <worker> <digest>`.
