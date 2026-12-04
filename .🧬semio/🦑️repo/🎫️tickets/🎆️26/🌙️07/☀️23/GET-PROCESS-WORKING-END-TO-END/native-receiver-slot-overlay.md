# Native Receive Slot Overlay Proposal

The recorded concrete slot-size failure measured 10,320 bytes for String and 10,304 bytes for u8 against the existing 9,968-byte ceiling. Layout inspection attributes 656 bytes to the backing-close dispatcher and 624 bytes to the output-retirement dispatcher. The slot enters output or pending-authority retirement only after the backing dispatcher, receiver allocation and retired header are terminal.

The generated `native-slot-overlay.patch` proposes an inline enum for those mutually exclusive dispatchers. It creates the Retirement variant only when a retained output or pending authority needs it, and quotes and pays a separate one-work, enum-sized transition after backing is terminal. Idle authority and binding closure remain on their existing path. Existing original-loan and recovery routing remains specific to the active dispatcher. The generated `native-slot-overlay-test.patch` proposes an actual original-Source recovery law for an owned String output and retains both pinned size ceilings.

The proposed sources pass rustfmt parsing. A stand-alone layout model using the measured aligned field sizes produced a 664-byte enum instead of 1,280 bytes, saving 616 bytes; the actual type layout has not yet been compiled. The new law has not been type-checked or run, and its exact underfunded-transition behavior still needs explicit verification. The live value source and test have not been changed. Coordinate with the Demonstrator and native builds before any application, then run the actual size and funded/recovery laws before accepting the compaction.


## Admission Piggyback Audit

The existing owned-retirement admission returns the exact allocated retirement owner and its receipt; `RetainedCloneClose::from_admitted_original` can seat it in a vacant driver. However, the current admission quote and receipt account for `Option<T>` plus the `ControlledRetirement<T>` frame, not explicitly for switching the overlay, installing the erased Box slot or initializing the new `FactoryTicketClose` metadata. Current close-start and authority-release code explicitly quote their state writes. The driver vacancy has six Option fields, including a large inactive reply payload; its 624-byte type size does not establish how many bytes an in-place initialization physically writes, nor does the language guarantee eliminate temporary moves.

For that reason a zero-extra-copy piggyback is not proven. A same-turn admission that explicitly quotes the exact additional writes could avoid a separate 656-byte transition, but requires a defined in-place metadata accounting contract, denial/recovery laws and measured actual layout. Reworking the dispatcher to initialize its large inactive reply lazily might lower that amount, but introduces new state and ownership obligations. Neither alternative has been implemented or accepted, and the original staged patch has been left intact for the isolated runtime test.


## Staged Rust validation

The actual proposed native-owned module type-checked against the same dependency fingerprints as the warm Process3D workspace. A Rust compiler layout probe measured 9,696 B for the String slot and 9,680 B for the u8 slot. Both are 624 B smaller than the original compiled layout and below the existing 9,968 B limit. The actual close enum is 656 B.

An isolated native compile and run of the real custody target under a 1,024 MB grant passed both laws. The new law preserves a String output in the slot, interrupts paid close posts, resumes their recorded effects and requires both slot and source to finish empty. The live framework files are still untouched. The separate 656 B transition's effect on smaller close grants remains under review.
