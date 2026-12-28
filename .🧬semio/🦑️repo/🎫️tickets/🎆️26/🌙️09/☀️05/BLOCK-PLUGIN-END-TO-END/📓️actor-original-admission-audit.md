# Original admission dispatch

The host acquires an admission before posting activation in `🎭️actor/📮️shard-client/🪪️exact-activation/🟦️.ts`, stores it on the actor activation, and sends it in the activate message. The shard loader exposes one callback that transfers the admission and its return handlers on adoption. The production component bridge and its segmented-download fixture now use that same callback contract.

`🎭️actor/📮️shard-client/📬️request-transport/🟦️.ts` dispatches turn receipts, producer holds, succession, unadopted activation, and closed source ahead of its generic request-response branch. It validates slot, actor, activation generation, operation and original generation; receipts and holds use a serialized return promise. The shard accepts a matching original-root refusal. The actual generated-bridge segmented scenario passed with one case and 191 skipped (`20261227T144112549Z-37124-wvmy3o`).

A separate pre-accept refusal remains to investigate: the shard loader rejects invalid activation generation or duplicate actor before setting its accepted flag, while the handler sends unadopted disposition only when accepted and not adopted; after a posted rejection the host stores the original closure waiting for disposition. This can leave custody unresolved in that failure case. No fix is claimed here.
