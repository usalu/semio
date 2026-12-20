# Playground Birth Capacity

The warden cancelled unadmitted root PID 37955 (alarm `37955.f7a7ed42`, exit 143) at 1,194 MB while the generated stage waited. In the actual root entry, `prepareRootPlaygroundBirthV1` awaited fresh capabilities before the React lazy root reservation was established. Fresh playground capabilities run the generated child at that point. The stage deliberately removes inherited grant variables and obtains its own independent grant; that does not reserve the waiting root process. The observed condition is therefore a pre-admission ordering gap, not evidence that a root grant was later dropped.

Fresh React source-cut birth and dispatch now run inside the existing root capacity wrapper. The admitted environment is carried through capability birth and dispatch; an existing inherited root grant follows the wrapper's established reuse rule, while the stage remains separately admitted. Received invocations, serve-existing, and other lazy React routes retain their prior paths. No timeouts, warden rules or custody checks changed.

Run `20261220T134320462Z-82904-gxkiin` passed six focused tests and 34 assertions, including neutral SQLite lifecycle vectors, failed-birth release, and actual entrypoint wiring. Run `20261220T134320462Z-82905-d380g4` passed the existing inherited-grant test. Scoped repo limits passed. The replacement managed outer `capacity run --memory=1536` remained queued at native capacity request `280b763f2be7e4f018816e962c125c37`, PID 74669, at inspection; its scheduler reservation is separate from the not-yet-admitted host grant. No duplicate product was started. Blocker `g1-m12-994` remains open pending actual launch verification.


## Pinned Root Import Correction

The outer wrapper later admitted but its actual child failed before birth: run `20261220T133906051Z-74652-4z29yr` reported the newly added helper undefined when the live root entry imported an older pinned birth module. The first helper-only tests had not exercised that root entry under a received implementation pin.

The guard now resides in `📜️script.ts`, the entry actually being executed, and the dynamic pinned birth import no longer requests the new symbol. It uses the pre-existing playground request parser, present in both live and held `7f11b95c346f`, and the same root-capacity wrapper and cancellation behavior. The former extra birth-module export was removed. Run `20261220T134815452Z-92875-cxsu3x` passed 7 tests and 37 assertions, including importing and exercising the real root entry within `withReceivedImplementationPinV1`. This pin-context test does not itself execute a full product launch; live admission remains pending.
