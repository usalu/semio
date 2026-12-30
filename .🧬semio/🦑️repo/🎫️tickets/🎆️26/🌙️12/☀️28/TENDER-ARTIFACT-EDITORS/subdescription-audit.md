# GAEB subdescription audit

The existing GAEB reader projects only the item's own Description into `Item.description`. The GAEB writer emits that text as an ordinary Description and does not create SubDescr elements, so projection into text retains visible content but cannot preserve subdescription structure, identifiers, quantity semantics or bidder response fields across GAEB export.

The original priced-subdescription guard in `formats/gaeb.ts` checked `UP`, `IT`, `DiscountPcnt`, and `VAT` only in price-verified phases. It omitted `UPComp1` through `UPComp6`, which `formats/commercial-xml.ts` explicitly recognizes as monetary subdescription fields. The separate mixed-VAT guard had the same omission. Detect monetary fields and response-requiring flags in all phases so unsafe projections receive commercial warnings before use as bids, orders or invitations.

Commercial warnings on the model prevent normal bid/order creation and price merging; X85–X87 reject warnings during price-verified import. X84 retains warnings as incompatible offer details. General exports can still produce a simplified copy, and standard GAEB does not carry the warnings; the existing interface warns that other applications may discard them. Preserve the original and make projection losses visible when reviewing export.

`formats/commercial-xml.ts` records subdescription number, quantity, unit prices, price components and discount, but does not itself record the nested description text or flags. Review of original commercial source is therefore not a substitute for preserving the original XML.
