# Linked reads of local documents (browser)

2026-12-23. Result: **proved; not fixed.** The fix is larger than about two hours. No shared file was edited.

`W` = `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker`, `L` = `W/🧷️actor-reservation/🔗️linked-read`.

## Proof

`link-read-local/proof.ts` (loader: `link-read-local/hooks.mjs`), from the repo root:

```sh
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/ENERGY-PLUGIN-END-TO-END/link-read-local"
node --experimental-transform-types --no-warnings --import "./$T/hooks.mjs" "$T/proof.ts"
```

It opens a folder-bound EPW with the real `openArtifact`, then asks the real `ReservationLinkedReads` of a hub-space requester for its head. Red as expected:

```
space-keyed lookup finds it: false
linked read: link-read.target-unavailable
linked read with the lookup forced: link-read.target-unavailable
```

Two independent reasons, both at `L/🟦️.ts` lines 83-86:

1. `artifactState(artifactId, session.scope.spaceId)` builds the hub runtime key, so a local document is never found. This fails first.
2. With the state forced under that key it still fails: no `executionTargetLease`, no `browserActorReservation`.

The existing `verifyLinkedReadLedger` passes under node 24 with the same loader.

## Other plugins

No working read of a linked local artifact found. Energy is the consumer of link reads; BIM "underlay" is the storey below; Layout keeps a proxy data URL in its own snapshot; no hit in Flow. The only path without a lease is a snapshot pin, which reads a hub blob.

## Why a store-worker lease does not fix it

- **No component.** A lease is verified component bytes, descriptor and a hub-issued actor grant. For a local document the worker has none of these and no source for them.
- **No head.** For a folder-bound document the worker holds the archive `{parent_pack, parent_spr, members}` and a `schema` string, not a dialect. Once history grew, `parent_pack` is not the head (`link-read-closed.md`, Native). Whether an imported EPW has grown history is not verified; if the import is a mutation, serving `parent_pack` returns the empty document.
- **Often nothing at all.** `resolveDocumentOpeningBindings` returns no bindings without a space, so an "Open file" import has no persisted state in the worker. The page's plugin runtime holds it.
- **Local requester.** Only `W/🧷️actor-reservation/📤️turn-effects` serves `link-resolve`. I found no handler in the page runtime, so a local energy document gets no answer from anywhere.
- **Access.** The worker cannot tell whether the reading document holds a link: the guest passes any link, limited only to the space. For hub targets the hub's space bounds this. Opening device-local documents to this path would let a shared-space actor read any of them by id. It needs a user grant or a host-side index of the requester's links.

## What is missing

1. A decision: may a shared document link a document that exists only on one device? Its other members can never read it.
2. A provider of head bytes for local documents. The candidate is the page runtime (it holds the live guest and can export `semio.snapshot.pack`), with a new page-to-worker request/page/cancel protocol like `W/📤️document-archive`, schema first, revision pinned, EN and DE refusals.
3. A `link-resolve` handler in the page runtime for local requesters.
4. The access rule of the last bullet above.

A closed local document additionally needs a read-only guest to replay `pack` + `spr` (the missing `HeadMaterializer` / `LinkedTargetStore`).

## Edit list

None to apply now. The only shared seam already known is `L/🟦️.ts` line 86 (`if(!target || !lease?.live || !reservation)…`), where a local provider would be asked before refusing; without items 2 and 4 an edit there changes nothing safe. Hub path untouched.

## Possible shorter route (not verified)

Create the imported EPW in the energy document's hub space instead of as a device-local document. Then the existing hub path reads it while its tab is open, with no framework change to the lease. To check: whether "Open file" can target a space (`🏛️ShellHost/📂️picked-file-opening`, `🧭️opening`).
