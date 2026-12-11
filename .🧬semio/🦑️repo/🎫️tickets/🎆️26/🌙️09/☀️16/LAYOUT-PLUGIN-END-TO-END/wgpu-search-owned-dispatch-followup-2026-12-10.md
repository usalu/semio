# WGPU Search Owned Dispatch Follow-up

The active Search route constructs a stack-local admission and awaits it inside PointerCtx::activate_search_item. RuntimeDispatchReturn::run holds the interaction and original dispatch cursor until that await finishes. The presentation marker is bound to the exact candidate by the Chrome build and acknowledged after both presented-input and presenter-gate acknowledgements, but its result currently does not release a command.

The deferred cursor is installed during frame completion and runs in the next frame before that frame builds. Reusing it safely needs a pending admission in the interaction, a durable qualified session/document witness, a successful matching presentation acknowledgement that changes that admission to runnable, and an owed settle or equivalent wake after that acknowledgement. Deferred execution must check the witness before taking the command, maintain single ownership across spawn refusal or cancellation, and report dispatch errors through note_dispatch_fault. A stack-local future or a marker-only state change cannot meet these requirements.

The source was inspected live; no implementation or regression was changed in this follow-up. No mounted presentation or successful compilation is claimed. The host capacity gate reported memory shortage and swap pressure; lightweight reads used the registered Node tool.

## Settle and User Activation

The native and wasm settle routes consume PointerCtx::settle_pump_step and can provide a post-acknowledgement execution owner. However dispatch_session_command_with_view also routes file pickers and clipboard commands that require the original user activation. The existing settle-pump fixture expressly guards that gesture-bound work stays in the original interaction. Deferring every command or every migrated job would violate that contract.

The manifest InteractiveJobClassification::Migrated documents interactive job dispatch only; it does not assert activation independence. Layout export jobs have HostOnly publication contracts and bounded proofs in plugin-internal factories, but those proofs are not a shell-readable command disposition. Therefore this investigation could not establish a generic safe predicate for the proposed partial handoff. The next implementation needs an explicit schema-backed activation disposition published to the shell, along with bounded admission, exact session and package witnesses, acknowledgement release, and cancellation terminal custody.

## Proposed Activation Contract

A command-level activation disposition can distinguish immediate dispatch from an explicit after-presentation attestation that neither dispatch nor resulting host effects need transient user activation. The conservative immediate value preserves existing gesture-bound routes. The six Layout media exports have host-only publication contracts and are candidates for the explicit disposition. A neutral four-case fixture covering missing, immediate, after-presentation, and invalid values passed an independent AJV schema check; the temporary Rust round-trip regression was not run.

The schema, declaration and fixture prototype was removed when the consumer could not establish cancellation custody. No unconsumed activation field or Layout declaration is left by this investigation. The contract should land with its consumer, exact session and package validation, and an owned terminal on cancellation; the manifest TypeScript generated twin must also be regenerated.
