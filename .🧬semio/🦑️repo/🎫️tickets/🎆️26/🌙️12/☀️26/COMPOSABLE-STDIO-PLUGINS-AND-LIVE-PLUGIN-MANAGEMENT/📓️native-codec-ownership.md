# Native codec provider ownership

The native receipt projection validates its provider against an explicit trusted plugin and component package identity. The provider ID is derived from the plugin ID. Canonical lowercase IDs, the exact package identity, and the complete factory and receipt bijection are checked before a catalog is accepted. A receipt must belong to the same owner and cannot be missing, duplicated, or point outside its artifact-owned source directory.

The current stdio producer supplies its existing stdio identity and complete receipt roster. The video-first migration can supply the video identity and its selected factories when the video guest, native authority, trusted publication, and descriptors move together.

The native authority consumes the same explicit package identity and a caller-supplied compiled receipt roster. Both the expected roster and the incoming receipts must belong to the exact package and version. The stdio provider continues to call that path with its full compiled roster. A Rust regression constructs the AVI and MP4 subset under a video package identity and checks the resulting bindings and refusal of wrong-owner or incomplete inputs.

The trusted publication path admits separate `stdio` and `stdio-video` provider identities and component paths. It checks every receipt against the owner authored in its artifact composition. The video-specific catalog schema refuses a mismatched package. A handwritten independent fixture passed source verification and Ajv validation while cross-owner receipt and provider substitutions were refused. The current AVI and MP4 inputs still name `stdio`, so attempting to publish them as video is refused until the producer cutover generates matching projections.

The focused trusted-publication suite passed seven tests using the repository test runner. A separate source execution verified all 35 current receipt owners, the 1,024-receipt bound, duplicate schema refusal, and cross-owner refusal. The source execution also admitted a handcrafted video-owned projection and rejected a different provider identity.

`repo test-file` passed the seven language-neutral owner identity cases with independent Ajv schema validation. All 35 existing stdio receipt source paths satisfy the tightened owner path rule. The Rust suites include the same identity cases, an AVI-only video projection with wrong-owner, duplicate, missing, and source traversal checks, and a video authority subset test. The `repo test-rust` run `20261226T185202907Z-10484-v4wmy1` stopped before compilation because the shared DWG workspace referenced a missing package manifest. The Rust changes require compilation and execution once the workspace is whole.


## Family owner release follow-up

Composition now generates owner-scoped receipt projections, publication payloads and authored factory mappings; its prepare target declares each family output. Runtime native authority selects compiled providers by exact generated owner identity and validates owner-specific descriptor kinds and catalog contributions. JSON open-target ownership follows `stdio-text`. A language-neutral fixture records all 12 current receipt partitions and tests the production publisher under strict Ajv. The coordinator independently ran the production publisher for all owners and checked 36 source digests with Node SHA-256. The publication and native authority suites remain queued for host capacity; the earlier video guest test stopped because the Hub Cargo.lock was out of date before the coordinator repaired the workspace/lock entries.
