# Native CreateApp source wake

The held `bim-native-pages` binary logged boot begin and then parked all workers. The trace alone cannot select a pending future: boot first refreshes extensions and then opens the boot app. The native extension listing itself is synchronous.

The held CreateApp source has a confirmed independent liveness defect. `KernelConstruction::admit` can return pending after a deadline or exhausted turn, but the client notification was only set on completion. Once the source caller is ready, its worker does not repeat borrowed-input admission; the waiter can therefore remain parked.

The live source now requests one client wake when a pending admission has consumed retained stock or fuel, and retains a WorkLimit refusal if it cannot progress. The final publication turn receives the same treatment. The test drives the actual outcome handler with both fixture witnesses and verifies paid owner cleanup; it synthesizes the witness rather than forcing a deadline in a real constructor.

AJV independently accepted the fixture and rejected a missing pending-admission property; an independent boolean oracle checked both fixture cases. Pinned nightly rustfmt parsed the source and test modules through the light Node route. Rust compilation remains unverified. A fresh native build and runtime acceptance are needed to determine whether this defect caused the observed boot stall.
