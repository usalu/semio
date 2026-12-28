# Atomic activation manifest publication

The kernel activation registry can compare an entire candidate set against exact predecessor objects before making any change. Duplicate plugin IDs and stale predecessors refuse the whole batch. Publication then takes one synchronous step and returns individual release handles, each scoped to its exact manifest object. Ordinary registration and the complete build-time catalog both use this path. A failing module URL projection during catalog startup leaves the existing manifest set intact.

The [direct kernel proof](activation-manifest-batch-proof.ts) reproduced the missing batch method and passed all eight authored cases after implementation. The portable fixture covers a coherent replacement, a stale later entry, duplicate IDs, insertion of a missing prerequisite and a conflicting expected absence. SQLite independently checked those admission outcomes. Additional cases checked identity despite equal metadata, release isolation, predecessor change during input capture and refusal before a failing catalog projection could publish. Scoped source limits and the 37 authored React lifecycle bodies passed.

This establishes the registry's synchronous publication boundary. React's staged handle ownership, resident roster, retirement seals, and session restoration still need to share a group commit before a lockstep reload is complete.

## In-flight actors

The actual activation regression reproduced an older module continuing after its manifest was replaced during asset loading. The registry now checks the exact manifest before sending an activation and before marking an actor resident. It disposes a superseded shard activation, makes cancellation effective while an actor is still opening, and keeps the original manifest identity with a suspended checkpoint. A replaced manifest cannot silently resume that checkpoint. Fresh extensions also check the exact parent owner while opening.

The direct runner passed 31 current bodies across the new batch and actor cases and the existing component and package-asset suites. This includes normal component-specific resume and loading the new generation's own assets. These are direct authored tests. The managed full runtime suite and rendered smoke remain outstanding.
