# Official Bounded Run Linkage

The bounded run reached managed readiness and verified its instance, then Bun aborted during module linking because `finishOwnedCommandChannelInputV1` was not exported by the owned-execution port. No `journey.json` was produced and no browser journey verdict exists.

The live owned-execution entry point now reexports the symbol from its capture module; its package execution entry point reexports it in turn. A direct Bun import of that package entry point resolves the symbol as a function. The recorded failure therefore cannot be reproduced from the current source, and the bounded journey needs a fresh scheduled run to establish browser results.
