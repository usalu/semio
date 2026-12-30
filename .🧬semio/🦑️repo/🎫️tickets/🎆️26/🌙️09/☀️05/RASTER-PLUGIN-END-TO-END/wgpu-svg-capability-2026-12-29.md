# WGPU SVG picture capability

The WGPU chooser and held-file door now use the same bounded SVG picture conversion as the React door, but only when the exact owning action declares the boolean `vectorPicture` capability. The accompanying declared pixel limit travels with the selection. Missing or invalid limits refuse SVG; an absent capability preserves vector-document input. PNG/JPEG retain their original bytes. Invalid capability vocabulary is rejected. External references and entities are refused before image decoding, using the existing typed file refusal.

The page transport creates an AbortController for each host request, supplies its signal to the SVG conversion, and aborts outstanding requests on worker close or retirement. A focused host race law aborts during image decode and verifies object-URL cleanup. A separate guest-triggered per-pick cancellation path was not established.

The neutral host fixture and WGPU page-host tests cover chooser and held-file conversion, rejection, vector passthrough, malformed capability, bitmap parity, and cancellation: 9 passed, receipt `20261229T213939542Z-99966-dr7m2a`. The existing independent Sharp SVG oracle was previously run against the same conversion helper. The Rust action-capability propagation and typed refusal have not been compiled or run in a packed browser. No claim is made for end-to-end WGPU verification.
