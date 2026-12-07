# Sourcing CF Emitter Freshness Audit

## Result

The canonical prototype descriptor emitter observed during this audit is not source-fresh for the held `cf67610f9b68a92aa12f62230ab3af86ed50c076a1f74346526c71d7dab2414d` cut. A new unpinned CF retained Sourcing owner cannot automatically reuse that complete canonical publication as fresh: the ordinary prerequisite must rebuild or find a later qualifying publication, although matching individual compiler units can still use the managed cache. No build, pin, signal, browser or receipt mutation was performed here.

## Evidence

The canonical product sample contained binary SHA-256 `f3a9b5730fec5b1c7a92509be4c921b0e7ae6546a3d2cb83d819945d9dc9a4d9`, compiler receipt `1f215d8f08b017506c6a4b9c92535cd256174119e9ca2df6fd94975e90354897`, and retained index `b4d913886f7473d9e08bd7e49cde303845112763ec79c5bedf59d35369bb1a93`. Receipt status was zero, cancellation false, and 596 Cargo units were recorded; its compiler source root was managed snapshot `eae0788f369b`, not CF. Index receipt SHA matched the receipt, and both hashes were unchanged at a second read. The full CF `.snapshot.rows` hash matched its metadata digest. CF ingress physically hashes to `f0f18862bc6bcc6c23d5445e7959b0d8b94ae0c2fb8f946cb74480bceb8d1ae0`.

An independent mapping of the receipt's snapshot-root authored file inputs to the CF sealed inventory found 2,113 checked, 18 changed, zero absent. The changed trace ceilings file's CF physical hash independently matched its inventory row (`911c28e83a14d67137d1b11e7f0eb0cc94903f72b3f17f8f9785e2380142c69d`; receipt expected `d363cfe72d4ee9f81ef815642f3396b723da6b865ba7fa038e50b3e366c3dc0b`).

The existing read-only production helpers `staleDescriptorEmitterInputsV1` and `staleDescriptorEmitterCargoInputsV1` were run on the decoded canonical receipt, CF source root, original workspace and retained index file map. They reported 2,113 authored inputs checked, 18 stale, and **zero stale Cargo manifest/configuration/selected lock-closure inputs**. This independently confirms the source mismatch even though the helper's Cargo freshness check accepts the selected closure. The invocation read existing files and did not acquire the artifact's production lease, prove blob/index integrity exhaustively, or establish that a concurrent replacement cannot occur immediately after the final sample; the reported verdict is a bounded diagnostic, not issued selection authority.

## Consequences

For unpinned prototype component selection, `ensureFreshPinnedDescriptorEmitterV1` calls the managed freshness prerequisite against its selected source root, then rechecks source and Cargo freshness and retains a validated binary/receipt/index pin under its actual custody. An authored-file mismatch requires rebuild despite the matching Cargo closure. A source build can still restore individual exact compiler units through the ordinary cache; the current receipt does not prove a full reusable CF artifact. A separate canonical publication can change between the sample and selection, so the actual owner must re-evaluate under its own issued control rather than trusting this historical sample.

The supervisor reported that its standalone emitter compiler reached the subsequent wasm stage; that observation is not reverified here and does not prove that the retained dev owner selected this publication or completed boot. Preserve active ownership; before acceptance require the exact held CF, selected current tool and compilation custody, complete component receipts, current ingress, serving lease and bilingual browser results under their normal gates.
