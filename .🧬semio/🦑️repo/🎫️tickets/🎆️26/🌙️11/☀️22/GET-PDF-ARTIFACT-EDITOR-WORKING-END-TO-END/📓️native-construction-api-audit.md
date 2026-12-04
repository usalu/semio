# Native Construction API Audit

The failed cut 834b1a5712f9 referenced three receiving-effect field initialization APIs missing from its captured frame. The live frame now provides EMPTY_FIELD_COUNT, empty_field_demand and initialize_empty_field on the generic NativeReceivingEffect implementation, including the ValueError specialization used by the job constructor. Its 28 field declarations cover the live receiving frame, with an exact copy-byte quote before each field write. The public native-owned decoding facade re-exports that same receiving-frame type through the construction and decoding crates. The caller initializes those frame fields followed by its seven metadata fields.

Existing tests exercise every partial initialization cut and the complete vacant terminal frame, both directly and through OriginalConstructionAdmission, including the 32768-byte per-turn field limit. These live laws have not been compiled or run for this source cut. No edits or Cargo runs were made in this audit.

## R32 immutable surface check

The managed source root 83093a6b0617 includes the generic NativeReceivingEffect field initialization API and the plugin-root NaturalFileDecodeFailure export. The receiving-frame type reaches the native-owned decoding facade through unconditional re-exports, and the original_empty_fields macro used by job construction reaches the value facade through its unconditional initialization re-export. The TXT, PDF and XLSX controlled decoders use the same failure type as the natural-file cursor trait. No additional missing name was established among these direct surfaces. This is a bounded static inspection, not a compiler, complete dependency graph or feature-resolution proof.
