# Backbone close wire

Restored the missing close preparation and receipt types and parser against the adjacent Rust `CloseWireV1`: document, client and request identities are nonempty; an optional space identity is nonempty; receipt status is `ready`, `unsaved` or `stale`. The language-neutral schema closes each message shape, and the parser validates it before returning the original fields.

The focused test initially failed because the module was missing. The final run (`20261226T191301363Z-42660-v2z3mp`) passed 30 assertions across the neutral cases, independent AJV validation, and actual backbone request and response wire round trips. The separate TypeScript worker close endpoint was absent and is being handled independently.
