# Funded Retirement Peer Closure

Read-only signed fleet reads from g1-m17 supplied an authenticated funded retirement module, policy schema, intent module and the intent's additional required schema. Their SHA-256 values respectively are `2a3297ed5722df3ea855a217fe81b32f40d53de3b2986305392df8ffd5bb701f`, `90a918d9b1f0b2cc0e3b6154de9ded51a1afa46f06426a3d970c605c5e3bb609`, `55471ceda2ba6634061a9a464c32a917da7a7c4422f03c8825d0494960f3b6f4`, and `9dd42f7975f30210c19f0cd1c6941f1559a7e8afe18293149ef4a706025d0bc6`. All four are absent locally. g1-m14 lacked the three originally requested files. The fourth, `📓️intent/🔣️schema.json`, is a direct dependency of the intent.

The peer importer SHA is `011704eac5c40bc234244038a4229f0e3a362cfdaec7f3f6782b622650ae256d`; the live importer is `f379127c42cb7ffade25ecaf69698ef5d7c5defc5fa4dfea782e1410c39f612b`. Their funded continuation and preparation bodies agree; the peer loads these owners dynamically at the authorized entry points while live imports them statically. Peer storage schema and durability owner are byte-identical to live.

The closure is nevertheless incomplete: the intent schema references `RecoveredWitness`, absent in the live creator claim schema, and the live importer calls `captureRecoveredNativeCreatorClaimWitnessV1` and `verifyRecoveredNativeCreatorClaimWitnessV1`, neither of which exists in the live claim module. g1-m17's claim schema contains the closed witness definition and its claim module SHA `7fec90bcbe89beeb72599f68882e0daff9d1a85c21245627a9cba61a85fac746` implements both methods. Relative to live, that owner adds a recovered WeakSet, witness validation/capture/recheck, and marking of the recovered claim in the existing custody callback. It is an intact, differing live owner, so no peer bytes were overlaid or merged.

At initial inspection no files were changed; blocker `g1-m12-976` recorded the incomplete custody closure.


## Authenticated Recovery And Validation

After explicit coordination, the live claim schema and owner received only the exact additive peer witness hunks; all prior live bytes matched the peer remainder, and the recovered marker is scoped to the existing callback with a finally removal. All four missing files were restored byte-for-byte from g1-m17. The storage owner also lacked two funded retirement readers: its authenticated peer delta consisted solely of the existing cleanup-descendant import and the two exact guarded reader functions; the remainder matched byte-for-byte. The live importer was not changed.

Run `20261220T123927206Z-66062-is1ioz` showed the missing witness definition before repair. The final focused run `20261220T124429293Z-90969-dqhnum` passed 23 tests and 156 assertions across the witness, continuation, retirement and recovered-reader suites. Tests compare closed valid and invalid witness vectors with Ajv, use SQLite for independent continuation decisions, reject fabricated custody, and preserve the reader close and aggregated failure cases. The retirement harness and its fixture were restored from the matching peer revision; the recovered-reader harness was corrected to inject its existing declared post-body and close failures. Scoped `repo limits` passed for the restored owner files.

A read-only `repo cache status --language=en` completed after live source loaded. The full fleet parser test passed, run `20261220T124256621Z-87131-yfcb9v`. Parent independently observed that ordinary fleet native entry still uses the old sealed policy; installer and promotion remain separate. No cleanup or retirement operation was executed.
