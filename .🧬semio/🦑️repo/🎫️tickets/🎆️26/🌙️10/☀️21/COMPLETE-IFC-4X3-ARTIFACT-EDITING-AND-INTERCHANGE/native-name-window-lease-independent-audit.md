# Native Name: window lease and publication boundary

Read-only source audit, 2026-12-28. This supplements native-name-reactor-publication-boundary.md; no runtime or browser execution was performed.

## Finding

The existing two keys are useful constituents, but do not by themselves authenticate a selected Name rendered by one original job and used by a different staged job. SurfaceWindowLease identifies an unchanged registry address, registry version, mounted slot and slot version; NativeCloseKey identifies the live actor allocation and lifetime. Neither records a published tree, its UI revision, selected IFC GlobalId, document revision or monotonic selection generation. StagedWindowContextLease additionally captures OriginalContext and validates its source binding, parent, recipient, cancel token, deadline, epoch and observation time: separate jobs cannot be presumed to share those identities. A source lease may be copied, but this is not evidence that the later job owns the earlier successful render. A fresh capture in the later job independently proves its current context, not the earlier publication or A→B→A selection history.

## Anchors and limits

All paths below are relative to 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/.

- 🪟️surfaces/lease.rs:16–47 incrementally verifies the actual host roster and unique mounted slot, locale, window ID and kind. 🪟️surfaces/🦀️.rs:201–207 rechecks registry pointer and versions, and lends the actual view only for the borrow. update_view at 219–230 advances the registry version; remove at 271–279 advances it before taking a slot. Thus these operations revoke prior leases, including unrelated changes, but this audit does not establish that every semantic selection transition necessarily performs either operation.
- 🚪️lifetime/🦀️.rs:15–36 defines the native actor lifetime/allocation key. 🏃️runtime/🧰️ops/🖥️surface-render/staged.rs:14–20, 33–60 captures and checks the same original context, live instance and current source before and after the turn-bound borrow. Lines 62–68 permit retirement after source revocation and still validate original context and actor key; this is not an authenticated publication handoff.
- 🔄️turn/🎨️dirty-surface-render/🦀️.rs:58–89 reserves a mounted grant keyed to the live actor, commits through its receiver, and defers/cancels on no result or error. 🔄️turn/📥️receiving/forms.rs:31–40 uses a separately reserved grant for the staged form. 🩹️patches/🎰️surface-slots-and-reconcile-grant/🦀️.rs:139–162 shows commit_source accepts the tree into a retained producer after grant/closing/generation checks; it is not itself proof the host has published or acknowledged that tree.
- 🩹️patches/🏃️tracker-drive-and-work-predicates/🦀️.rs:280–300 advances the job into ready output: Published marks ready output, Empty advances the acknowledged revision without a patch, Pending retains work, and fault records failure. 🩹️patches/📬️ready-patches-and-publication-acks/🦀️.rs:24–41 checks actor key and generation during ready-patch extraction; lines 108–126 match acknowledgement to surface, generation and current revision and check resource-loan retirement before advancing acknowledged revision. An old-generation acknowledgement can be consumed without advancing the current revision (lines 114–115). A proposed Name receipt must bind the correct successfully committed selection and exact publication/ack semantics; it must not treat acceptance, pending, failure or consumption of an obsolete acknowledgement as publication of the selected state. The empty-output path also needs deliberate handling when the already-published tree remains unchanged.

The narrow owner seam is therefore a host-owned, revocable witness tying the exact rendered selection and document preimage to the corresponding successful surface publication and live instance, with monotonic invalidation at selection/instance/surface changes and revalidation during later staged work. This is a design constraint, not an assertion that the current APIs already provide that witness.

## Exact audited preimages

SHA-256 of current source bytes, relative to the reactor directory above (repo read receipt 20261228T160244139Z-52158-4r7pg7):

- 🏃️runtime/🧰️ops/🖥️surface-render/staged.rs: f881340baeffadd36a55b047b90ed011ab58ca08adc5edacf3f99af23ef3cfc5
- 🪟️surfaces/lease.rs: 732e915bbd74b9298354976abb475264bb607c752889f16b724a35f67b6331c7
- 🪟️surfaces/🦀️.rs: 370360deea3be8a6312fbf846cd7de18b3b39e4792ed2e5f21ea1a7b6e9ec36e
- 🚪️lifetime/🦀️.rs: dda34288980a4e9d39a209050f386d2f5f82c47e8ec8e703b646c751ccf3e44a
- 🔄️turn/🎨️dirty-surface-render/🦀️.rs: 502f2820bee04053ed4cf0037dcacc010b43ba6099d4dce4a6ad8fd9d67e71aa
- 🔄️turn/📥️receiving/forms.rs: 6f983591f622603f13440f758f1d0e2baddd345b1b456d4fbb89ad902a5b6381
- 🩹️patches/🎰️surface-slots-and-reconcile-grant/🦀️.rs: 1dce320302c92b2eb556afd89988d5f8d90378dfeb5f08a078db2ed54c1a4dd6
- 🩹️patches/🏃️tracker-drive-and-work-predicates/🦀️.rs: c60917d186e9587a58f7058560c20c6abdc9e50ab1853a0ca0da5cdc97bf1f7f
- 🩹️patches/📬️ready-patches-and-publication-acks/🦀️.rs: 6e79cd27bce8ae2f681eeb40987434ea1bbedbeb068c1d03e5b471f2e4827295
