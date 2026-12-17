# Decoder loan issuer boundary

The active `semio-framework-value-native-decoding-retirement` package defines only the public `NativePreparedDecodeControl` trait with four operations and depends on `semio-framework-value-control-physical`. Neither package holds a decoder, allocation ledger, original construction loan, or original Work loan. The trait can be implemented outside its owner.

`control-physical` is a leaf contract for physical grant/progress/refusal and Source-turn types. Original Work and construction live in separate higher contracts; the native ledger lives in `semio-framework-value-receiving`. `NativeAllocationIdentity::issue()` is publicly callable. Consequently adding a public function that combines an identity, Work and recipient would not prove they were borrowed together from a genuine decoder. Adding those higher contracts as physical dependencies would invert their existing dependency direction.

A sound capability needs a single issuer-owned lower object that actually owns or borrows the same ledger and the live original Work and construction recipient, validates the effect action and Source while those loans are live, and issues a private-field witness. The frame's arm and retirement must accept only that witness and compare its stored ledger/recipient/Work against fresh witnesses from that same issuer. This likely requires moving or factoring the joint decoder-loan owner below both frame and decoder, or sealing an existing shared owner with an equivalent capability; the current physical and retirement trait packages alone cannot issue it. A public trait callback or caller-supplied tuple is insufficient.

No runtime code or manifest was changed. The offline quiescent fence remains unpromoted; its authored issuer tests have not run.
