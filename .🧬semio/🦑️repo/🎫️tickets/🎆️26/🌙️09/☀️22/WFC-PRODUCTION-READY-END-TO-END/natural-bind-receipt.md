# Natural bind receipt

Restored the missing `📥️open-and-bind/receipt.ts` module. It forwards the original owner, action and arguments and awaits the input outcome; refused and superseded outcomes reject so the open-and-bind flow reports failure rather than claiming success.

Focused Bun tests passed for applied, refused and superseded outcomes (3 passed). The WFC application linker passed with 2,031 modules, reported by the coordinator.
