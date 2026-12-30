# 🧵️ One hang of a replica-git test

`tests::concurrent_commits_are_linearised_on_top_of_the_incoming_one` (2026-12-22, round `fix-round`, 14:1x).

## Known

- It passed the "over 60 seconds" notice and was ended by the 300 s limit of the test runner, without using CPU (reported by the coordinator).
- The other 37 tests of the crate had finished.
- It passed in the rounds before (`set-round` 13:41, `merge-test` 07:06), after it in a rebuilt crate (38/38) and in repeated runs of that binary.
- It calls `linearize_ref` and git commands only. No test of the crate uses the history path set.

## Not known

The cause. No sample of the hung process was taken.

## If it returns

Run `sample <pid> 5 -file <ticket>/🗑️generated/linearise-hang.txt` and `ps -o pid,ppid,etime,command` for its children **before** the time limit ends it.
