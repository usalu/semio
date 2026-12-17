# Process3D typed child inventory

The proposed wrappers protect the exact persisted child dialect: stock and tool require `s.stdio.semio/v1/brep`, steps require `s.stdio.semio/v1/flow`. The wrapper keeps its inner child private and exposes immutable dereference only. `try_wrap` returns the unchanged owned child on rejection, including its materialized owner. Composition delegates directly to the existing child visitor and preserves its funded step and fields. The staged foundation is additive and is not wired into the production snapshot; it does not yet justify narrowing the editor factory.

## Required integration traits and boundaries

| Boundary | Existing trait or API | Required wrapper work |
| --- | --- | --- |
| Constructors and owner attachment | `ArtifactChild::new`, local owner/text attachment, consuming transfer | Validate every constructor; provide owner APIs without exposing mutable dialect fields. Preserve owner and errors on rejected conversion. Audit all call sites before replacing fields. |
| Composition | `ChildFieldRefs` | Delegate to inner visitor. This is the staged compositional step. It enforces correctness only when every route into a wrapper is checked. |
| Plain value encoding | `ToValue`, `ArtifactCanonicalJsonTree`, `BorrowedDslRecord`, `BorrowedDslField`, `DslField` | Delegate output and projection without altering shape, charges, or documented APIs. Validate all value decoders; separate controlled versus ordinary decode. |
| Native controlled receive | `NativeReceive`, `NativeRecordFields`, `NativeReceiver`, `DslReceivingField` | Implement a checked receiving state before ownership transfer, including funded work and recovery. The existing native child map is infallible and cannot reject a wrong slot after consuming a header. |
| Owned scalar receive | `DslOwnedReceivingField`, sealed `OwnedScalar` | Validate before moving from source; preserve source on failure and account for inspected bytes. Verify all retirement/error paths; do not make a conversion callback an uncharged unit. |
| Retained ownership | `RetainedClone`, `RetireOwned` | Delegate cursor state and preserve budget accounting, cancellation and ownership. Only basic retirement delegation is staged; retained clone remains unimplemented. |
| Generic restore | `ArtifactStore::child_restore_projection{,_for_read}` | Uses `ChildRestoreProjection::from_snapshot` directly, so an app-only validator does not cover it. The snapshot fields must become checked wrappers at decode and construction before the reduced factory can be safe. Paged restore is currently unsupported by the default owner and must remain explicitly so unless implemented. |
| Record derives and SQL/text/archive | `DslRecord`, `ToValue`, `FromValue`, generated record and pack parsers | Build every ingress against wrappers; add wrong-slot tests at real native receiving, retained store restore and independent encodings. Validate decode and reconstruction rather than only schema-level JS. |

## Remaining proof and rollout

The fixture `process3d-child-dialects.json` and AJV oracle cover accepted and rejected dialect combinations, but they do not prove Rust funded decode, the mutable-child invariant, or the real store bypass. The foundation module is intentionally not a complete feature or an approval to apply the scoped-member cut. The next review must establish the exact decode cursor and work/retirement contracts, then stage all field substitutions, constructor migration and native wrong-slot tests atomically. The existing snapshot has publicly mutable raw children; no generic factory restriction can substitute for validated construction and decoding.

## Staged checks

`stage-process3d-child-wrapper-foundation.mjs` dry-preflights the additive module against the current snapshot and performs no writes. The staged Rust unit test exercises accepted/rejected exact dialects and actual `ChildFieldRefs` projection, but has not been compiled. The independent AJV oracle passes eight neutral cases. A rustfmt request waited for machine capacity and was cancelled; no native syntax or build success is claimed.

## Additional reconstruction and mutation owners

The binary mounted snapshot receiver constructs each tool with `process3d_field` and pushes it into `tool_solids` in `🚪️io/💾️binary/📸️snapshot/🦀️.rs`. The stock replacement mutation carries a child handle separately from the snapshot. Their typed fields and decoders must change in the same patch as the snapshot. The wrapper now stages explicit local-owner and text mutators and delegates canonical/controlled output and borrowed schema metadata. These additions remain uncompiled and do not implement validated input.

## Checked ingress stage

The repository already has `semio-framework-value-native-owned-try-map`: `NativeTryMappedReceiver` receives a real child owner, maps by reference under `NativeDecodeControl`, and retains and retires the intermediate owner on both success and refusal. The ticket-only checked-child overlay uses it and stages a receiver law driven through the first-party funded Source/effect driver. It also checks bounded DSL/value headers before scalar or decoded ownership moves and derives retained clone. This is parsed and dry-anchored, not compiled or mounted. The borrowed DSL receiving path still needs its own paid checked transition; the snapshot, replacement mutation and mounted binary reconstruction have not been converted. Because these boundaries are not yet coherent, this overlay must not be composed as a production change yet.

## Field and roster composition

`compose-process3d-checked-members.mjs` combines the checked receiver, typed stock/step/tool fields, constructors, stock diff and replacement mutation, mounted binary and SQLite reconstruction, schema/TS projections, fixture, and scoped BRep/Flow member roster. It currently preflights 33 files with TOML and pinned rustfmt syntax checks only. The new lower Flow converter stays independent of the model; the model constructs the checked child at its authoring boundary. The neutral SQLite fixture preserves distinct child and target IDs.

The binary mounted owner currently starts with blank raw child placeholders; this stage replaces those with exact-dialect placeholders that allocate strings during construction. Admission of those allocations must be proved or the owner must stage optional typed child slots before publication. In addition the funded borrowed receiver failure/cancellation and real mounted restore must be tested. The composite is not approved to mount and has not been typechecked.

## Allocation-free mounted candidate

The optional-child overlay replaces the two mounted candidate placeholders with `Option<ProcessBrepChild>` and `Option<ProcessFlowChild>`. Both must be present on the complete token and before handoff; the handoff transfers owned fields without cloning or constructing a new dialect. Staged unit laws cover a missing pair, a single child, a successful one-time transfer, and a close after one child. Composite rustfmt/TOML preflight succeeds.

The existing `RetainedTypedPackOwner::close_step(&mut self) -> bool` carries no effect or release-credit parameter. The generic mounted session calls that method and reports one released item; the current Process3D owner drops the entire retained candidate in that one step. The staged cancellation test therefore proves only terminal settlement, not bounded funded retirement. A real funding proof or a shared protocol/owner retirement redesign and allocation-observed cancellation law remain necessary before mounting. No native build was run.

## Progressive mounted close and focused compile

`stage-process3d-mounted-progressive-close.mjs` drains one typed rule, parameter, capability, machine, timeline step or tool row per close call, and holds incomplete machine/capability frames in fixed `Option` slots instead of pushing them into vectors during cancellation. Its staged law checks one timeline/tool row per call under the first-party allocation observer. The source is not compiled or run. Erased record/sequence/statement frames, fixed-field/string deallocation, vector allocation release and the generic caller's zero-byte release report are not covered by this local row bound. `RetainedTypedPackOwner::close_step` has no effect, byte budget or release-credit argument, so it cannot establish byte-funded release; a shared protocol correction is needed for that stronger guarantee.

Once the full candidate is mounted and capacity is available, the narrow first compile is:

`SEMIO_OFFLOAD=never SEMIO_UNIT_CACHE_REMOTE=off repo cargo --store=shared --configuration=prototype --parallelism=1 -- check --manifest-path '✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📦️packages/🦀️rust/Cargo.toml' --lib`

This checks the model library without intentionally selecting broad editor tests; it does not compile the staged test-only laws. Its actual dependency-unit peak has not been measured, so less than 3 GiB cannot be honestly guaranteed. The scheduler must retain its normal capacity admission. A separate narrow law harness and actual measured graph are needed before asserting that bound. The command has not been run while active Wasm and native work compete.
