# Source recapture parent authority

Release 20261227T085148484Z-93828-em8qde attempted an automatic fresh planning cut after the graph reported a source added after its prior cut. Fault 1fd187b6 identifies withScriptProcessEnvelope followed by snapshotFillHashesV1. The hashing boundary used process.env instead of the active issued parent, so an in-process retry could receive an unrelated or absent parent envelope.

RepoScript now projects its actual issued invocation into its graph planning environment. The registered snapshot refresher receives that environment, and snapshot capture and lane advancement pass it to the native source observer. The existing nested-envelope verifier is unchanged and rejects a foreign parent. Both full and incremental hashing use the same environment.

Focused regression red: 20261227T090509597Z-28618-gvedh1 reproduced the same refusal. Green hash suite: 20261227T090532485Z-29564-p2xg1v, 2 passed; the existing fixture uses Python hashlib as independent byte oracle and the new case checks both the issued parent and foreign-parent refusal. Green snapshot read suite: 20261227T090606147Z-30853-wvfzx1, 7 passed; existing Ajv and Python fixture validate the neutral planning contract and the new case checks active request propagation. No full release was run by this work.
