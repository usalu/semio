# Copy destination birth and witness audit

The original native app birth creates a new document ID, but the currently exposed witness does not by itself prove that the document remains untouched from that birth. No acceptance or product code was changed.

## Actual birth path

- Reactor `📦️instances/🚪️opening/🦀️.rs:22–26` retains the opening purpose, the opening operation and generation, and the original source identity. Its continuation checks the same operation/generation/source. The app factory `🧵️instance/🧱️construction/🏭️factory/🦀️.rs:49` invokes `OriginalArtifactStoreSet::admit`.
- `🧵️instance/🌱️initialization/🏪️stores/🦀️.rs:25–38` obtains the document lane's identity from `time_ordered_id()`, constructs the app's `A::DocumentGenesis`, and transfers the four actual stores. `🪪️identity/🦀️.rs:135–153` shows UUID-shaped timestamp/entropy/sequence construction; it is an identity generator, not evidence that an existing persisted record or second mounted app cannot have the same ID. The distinct-donor comparison remains necessary.
- `🔌️plugin/🌱️initialization/🌱️genesis/🦀️.rs:196` builds an empty document envelope from the app's real genesis and admits an initializer on the same step context. `🏪️store/🏗️initialization/🔁️replay/🦀️.rs:280–286,654–658` records `cx.generation()` and constructs the store at its **checked successor**. Thus the original native birth generation is `opening context generation + 1`, not universally 0 or 1. The alternative non-original `ArtifactStore::construct_settled` path uses 0 (`🏪️store/⚙️engine/📥️lifted/🏪️store/🌱️runtime-seed-construction-and-owned-close/🦀️.rs:137`); that is not proof of this original path's value. The exact live opening-context constant, if any, was not established.
- `🧵️instance/🪆️children/📥️staging/🧱️components/🦀️.rs:90–117` initializes document incarnation to 0; `🔌️plugin-app-impl/🦀️.rs:1178–1180` exposes the witness as (incarnation, current store generation). The original app construction does not retain or expose the opening generation as a birth baseline in this witness.

## What changes it

Normal committed mutations advance the store generation; e.g. `🏪️store/⚙️engine/🧳️bundle/📬️commit/🦀️.rs:51` increments it, while the bundle admission `🧳️bundle/🦀️.rs:394` rejects exhaustion. `generation_now` can read an installed durable-group root's generation rather than the local cursor (`🖱️store-cursor-operations/🦀️.rs:23–30`). This confirms useful change detection, not a fully audited universal monotonicity theorem across every store replacement and publication path.

A same-instance direct document reset checks and increments incarnation at root commit (`🧵️instance/🪢️members/📥️staging/🗃️document-load/🦀️.rs:22–29`). The replacement publication checks the next incarnation for exhaustion and assigns it at commit (`🔌️plugin/🪜️maintenance-ladder/🦀️.rs:570–641`). Thus an already completed restore via those paths is distinguishable from its fresh pre-restore incarnation in that live app. A newly constructed app that is awaiting restoration still initially has the same kind of fresh store as a newly created app; purpose and pending restore/copy custody must be considered separately. Equality to a witness captured only at Copy Begin establishes no change *since Begin*, not no change since birth.

The `ActorInstanceOpenPurpose` stays in the opening source while construction runs, but this audit found no durable fresh-copy capability or original birth-generation baseline passed to `document_witness_state` or to the folder receiver after handoff. Different live instances may both expose incarnation 0 and the same generation. Activation/lifetime/instance-scoped authentication still distinguishes their operation recipients, but numeric equality alone is not uniqueness or exclusive fresh-copy authorization.

## Consequence for paged Copy

Keep BeginCopy refused. A sound integration needs an app-owned, operation-bound birth handoff or another proved existing authority that captures the actual initial witness and fresh document ID before normal use, excludes pending restore or other admitted work, and transfers the claim only to the same mounted instance/activation/lifetime. Admission and final commit must verify the live ID, original baseline and cancellation/retirement state, and retain exact donor/schema validation. An explicit handoff is a proposed design, not an already existing guarantee.

No neutral regression vector was added: the observed implementation supports a creation formula and specific transitions, but not yet an untouched-from-birth predicate to test. No native build or browser run was performed.
