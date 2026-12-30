# Graph Slice Capacity Triage

Play 20261220T201134526Z-70316-7evn0y ended in lacksFunding after a final-cut 1743 MB worker and a 1270 MB grant. The existing run-alone policy intentionally admits an over-grant worker below its measured size under a warden, subject to the absolute host ceiling.

The final-cut plan-grant-unfundable branch now records the actual error measurement and grant before invoking the existing run-alone decision. Previously goAlone could see no measured peak and refuse the already-minimal load. The broker and warden policy, cancellation and progress remain unchanged.

The full run-alone suite passed 9 tests in 20261220T203845970Z-70173-y0gtwf, including the independent Python oracle and a 1743/1270 final-cut refusal regression. The corrected regression was red in 20261220T203941010Z-71998-zfxxc0 against a ticket-only copy of the live owner with exactly the new line removed and imports projected to the original files: it reproduced the 1743/1270 refusal. It passed against the live fix in 20261220T203836119Z-69824-f807wd. The earlier red run had an incorrect fixture minimum and is not evidence. Fresh Play is required to verify the held production outcome.
