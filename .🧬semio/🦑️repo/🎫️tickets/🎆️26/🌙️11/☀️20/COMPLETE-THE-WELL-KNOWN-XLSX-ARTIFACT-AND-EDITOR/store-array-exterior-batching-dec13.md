# Bounded batching for array restore exterior comparison

The isolated Store phase batches ordinary exterior comparison using the smaller of the caller's copy and Work budgets. The mounted comparison driver explicitly identifies when another batch is safe. Allocation, frame release, cancellation, and source handback keep separate turns. A comparison batch covers at most 128 units of comparison Work before cancellation can be checked again. The Store sheds the growth quote when cancellation starts and releases every allocation through its original owner.

| Fixture with 2,200 characters and 28 nested elements outside the array | Single-step callbacks | Callbacks with 8 KiB copy grant | Callbacks with widest grant |
| --- | ---: | ---: | ---: |
| Exact match | 2,956 | 74 | 63 |
| Same-length mismatch at the final character | 2,951 | 103 | 92 |

The widest-grant fixture used 3,055 paid units of Work for the match and 3,109 for the mismatch, down from 8,841 and 8,827 respectively. Cancellation after frame-page allocation completed in 19 callbacks and released all measured bytes. The entire joined fixture passed all 16 tests in `20261213T101751251Z-40414-amu88d`. Libxml2 independently confirmed the exact and final-character mismatch outcomes in `20261213T101809709Z-40863-wkr4dw`. These counts measure the isolated Store/revision fixture with modeled framework receipt transport. Production wall-clock latency and memory use still require the registered workflow.

The patched driver is in the existing isolated FE overlay. The preimage-checked diff and Store phase changes are preserved under `🗑️generated/store-array-restore-source-reply`. The shared product tree was left untouched. Native whole-node clone and typed diff and inverse publication remain open. The whole-node clone investigation found dangling cached framework and XML library links, so the existing clone draft remains unverified.
