# WFC variant factory startup: ownership preflight

## Current authority and consumers

The existing WFC composition ships one aggregate component. Its five registration crates are decoupled from the aggregate, but there is no authored, built five-member WFC factory roster yet. The neutral roster examples therefore do not establish that production WFC currently satisfies a per-variant factory invariant.

The source factory-shards parser at `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🔎️discovery/🧩️factory-shards/🟦️.ts` validates unique members and globally unique apps. Its release roster requires a single codec owner and permits a single creation target. This metadata also feeds Cargo discovery, build planning, retained-browser paths, model reading and held-source verification. The existing PDF release has multiple editor dialects, so a global assumption that each kind has only one editor or one app is unjustified.

Trusted bootstrap binds the authored roster and component descriptors to the source cut. Its factory catalog package currently probes all owned kind/schema pairs against the one `codecOwner` component. It obtains Hub open targets and filters them against the verified codec rows. A per-kind probe cannot simply consume those already-filtered targets: the raw descriptor-derived target selection must first be separated from codec verification, then the filtered result verified against the selected components.

Checked group transport already maps each authenticated app to exactly one roster member through `factory_for_app`. The grouped loader verifies individual and merged descriptors and routes an open target to the corresponding member. The browser bridge can load the component supplied to it, but a missing supplied component currently falls back to a default; a real browser-path test must establish that grouped selection supplies the intended member rather than treating this capability as proof of startup correctness.

The Hub catalog's creation selector chooses an owner-preferred, most-general editor for a kind. Mixed registration, however, currently obtains the single codec owner's component and binds every `VerifiedNativeArtifactCodec` to that same guest. Even with a native codec, creation invokes the bound guest's genesis and verifies its document and history. Therefore splitting native codec code or merely changing UI activation does not give five authentic genesis paths. Hosted kinds have distinct owner/dependency handling and must continue to resolve to their true owning codec; they cannot be silently assigned the host's guest.

## Smallest candidate design and decision boundary

A format change is not yet demonstrated necessary. First establish, for the actual five WFC factory outputs, that every owned kind/schema has a unique selected writable editor under the same owner-preferred and most-general rules used by Hub, and that its authenticated app maps to exactly one member whose verified descriptor declares that target. The resulting kind/schema-to-member association is derived from already authenticated roster and descriptors. Do not select by app suffix or shard order. Explicitly refuse ambiguity, missing coverage, mismatched source or descriptor, duplicate ownership, unowned kinds and malformed member identities.

Probe each selected member for only its assigned owned schemas, preserving exact fingerprint and closure checks. Pass each verified member's component and its document-open package through mixed registration and bind each native codec to its own guest. Group preparation and verification by member so components and fingerprint checks are reused; preserve durable package identity, existing retention, budgets, progress and cancellation. Resolve hosted codec rows from their authenticated dependency owner, not from an inferred hosting editor. Ordinary single-component releases remain governed by their real authored topology.

This is a proposed consumer-driven change, not a proven drop-in implementation. In particular, verify that the trusted raw open-target derivation and the Hub creation selection use identical ownership and dialect authority, and check package lookup for grouped member component identities. If multiple legitimate owning factories can supply the selected target, an explicit schema-first kind/schema-to-factory declaration bound into source, transport and evidence digests may be required. Do not introduce such a shared format until a real ambiguous release demonstrates the need. The present singleton codec-owner field remains an explicit existing authority; a coherent implementation must decide its semantics rather than treating it as a dummy or adding a fallback that masks contradictions.

## Required proof before and after implementation

- Compile and describe the actual five app-bearing WFC members from one held source cut; check their declared app, kind, schema, complete coverage and component receipts against the merged descriptor. Fixtures alone cannot prove this.
- Independently check the same selected mapping and native fingerprints, then create every kind and compare its genesis document, history, schema and fingerprint with the corresponding real member. Include a wrong-member negative test, and ensure the aggregate's existing behavior is preserved.
- Exercise missing and duplicate member/app/target, ambiguous editor dialects, wrong schema, foreign kind, descriptor/receipt substitution, faulty probe, and a member unable to produce its claimed genesis. Assert refusal before publishing a partial catalog.
- Cover PDF's multiple dialects and a hosted-kind dependency to show that general selection and owner semantics remain sound; preserve single-component release behavior.
- At the browser and Hub boundary, prove actual selected component identity for each editor and viewer, creation, reopen and switch; verify no default component masks missing group selection. Include resource reuse, cancellation and retention checks.

No product source, WIT, shared schema, held cut or Pages content was changed in this preflight. No compiler or browser was run.
