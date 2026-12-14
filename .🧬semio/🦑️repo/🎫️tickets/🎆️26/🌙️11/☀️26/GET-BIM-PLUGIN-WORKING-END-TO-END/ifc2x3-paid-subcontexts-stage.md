# Paid bootstrap subcontexts

Private delta `ifc2x3-paid-subcontexts-2221-delta` has manifest `b6c97e5b640ce1b9de877ea3314161a7c87c8f29c234bdafb2412a465ff67dc2`, writer postimage `351721983b95217912837654c5264516b7a866d30b228907e37d34096c146ac8`, and writer preimage `4c9f015cbac2441c1764cc699a7a221b5340a74199c8b87e1118fc8e0e13e90c`. Hash and authority/retirement anchors verified; rustfmt passed. No runtime execution or typecheck.

The three source-ordered subcontext donors now have separate one-item paid PagedList cells. Existing bound read, context parent, ordinal progression and actual graph append remain in place. The existing array retirement now owns each paged cell through the same controlled retirement path, including an empty reserved cell on cancellation. Exact compiled size, strict grant and cancellation behavior remain unverified. Other inline families remain and the 4096-byte constructor is not yet resolved.
