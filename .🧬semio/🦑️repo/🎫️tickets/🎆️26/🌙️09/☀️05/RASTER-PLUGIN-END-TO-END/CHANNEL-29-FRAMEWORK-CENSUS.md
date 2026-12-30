# Channel 29 framework consumer census

The publication receipt schema and its worker fixture now use the action handoff owner's current channel 29; a live-owner check and independent Ajv validation prevent matching stale schema/fixture values from passing unnoticed. The current commit-witness vectors use 29 while their explicit older-channel refusal remains 26. The TS action, operation and watchdog tests use the exported action-owner constant instead of hand-written pins. Framework and OS contribution rosters declare the actual JSON literals and older hostile value; obsolete TS literal registrations were removed. The catalog hostile value and installation archive registration were updated as coordinated with the root owner.

The direct bounded census of these seven sources passed, 20261229T141046866Z-64939-fbkkqx. This is not a full census: the direct full source scan was stopped after about 45 seconds without output to avoid competing with the active build. Operation-start, completion and witness capability passed 15 tests, 4201 assertions, 20261229T141052804Z-65037-xct92n. Receipt roundtrip, action and Ajv passed 3 tests, 15 assertions, 20261229T141058362Z-65178-m4sqrr. Before the fix, the worker receipt decoder and independent live-pin assertion rejected stale 28 (20261229T140724199Z-59249-iy6nfs).

Other tests in those files expose separate existing harness drift: the mutation-barrier dispatch mock bypasses the action dispatcher now responsible for admission accounting; receipt registry tests expect outdated return values. The watchdog test requires Vitest fake timers, unavailable through Bun; a focused Vitest attempt reported a failure and was stopped during process shutdown, so it is not claimed green. No graph build or download was started.

## Runtime harness follow-up

The reservation facade now delegates accounting to ReservationActionDispatch. The dispatch test constructs that real collaborator and stubs only its admitted guest seam, preserving the barrier and publication receipt paths. All nine cases pass, 24 assertions, 20261229T141359537Z-68349-j1yqt5.

The watchdog test lacked the task title needed to subscribe to a completion and assigned both independent actors the same instance lane. It now supplies the actual lifecycle shape and distinct instance IDs. The actual Vitest runner passes its one test, 20261229T141510802Z-70067-urubrn; before that correction the focused runner failed at the missing completion acceptance, 20261229T141407616Z-68456-xuy6wy.

Receipt tests now follow the current void begin and posted-before-receive contract: five of six pass in 20261229T141550030Z-70945-rbspru. The retained sixth case demands timed expiry of a missing receipt, but the current registry has no timer/expiry facility. That law requires a separate production ownership decision and remains visibly failing; it was not weakened or silently skipped here.
