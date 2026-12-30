# Dedicated selected media effect staging

The anchor script stages 25 source anchors across 16 files, validated in memory without mounting. Kernel owns the equivalent tagged selector to avoid an SPR dependency cycle. Effect fields are port, parent_document_id and selector; the attachment selector owns a nonempty ID and 32-byte canonical_revision. WIT has a dedicated typed variant, and the friendly TypeScript effect uses parentDocumentId and canonicalRevision. WIT ingress and TS decoding reject empty or oversized identities, malformed revision lengths and unknown variants. The return walker reserves the ID and revision backing and the completion retirement owner retains all fields. Existing exhaustive agent-lane classification receives a file-download lane.

The staged TS tests cover exact Unicode and revision, malformed tags, lone surrogate, empty/overlong identity and invalid revision. Native JSON, WIT bindings generation, producer, codec builds, effect receipt/refusal and cancellation have not been tested. In particular, generated WIT names, the actual physical allocation and retirement receipt for the extra revision vector, the NativeReceive/JSON derived fixed array and all exhaustiveness must be verified before mounting. No build/test receipt is claimed.

WGPU bridge uses the shared actor wire converter. Its Rust shell's settings-and-dock-persistence handler currently wildcard-drops this effect. A safe implementation requires the original controller/actor-bound mailbox and verified-turn transport; it cannot be supplied by a raw command or a generic host-I/O request. Browser mailbox and host transport are owned by the coordinator. No native/WGPU dispatcher is staged.

The retirement law and its language-neutral schema both list the new effect. Their anchors validate; no runtime retirement proof has run.

Static trait inspection found generic array implementations for RetireOwned, ToValue, FromValue, and NativeReceive in the value framework. This supports the proposed fixed-size field, but is not a compilation or receipt test.

The script also stages a new shared language-neutral effect fixture and a Rust law comparing the framework ToValue/FromValue codec with serde_json as an independent library, plus a TypeScript assertion against that same fixture. Both new paths were confirmed absent. These tests are staged only and have not run.
