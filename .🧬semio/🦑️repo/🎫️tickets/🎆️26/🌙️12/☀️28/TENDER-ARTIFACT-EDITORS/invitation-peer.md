# Invitation intent in peer sharing

Tender documents can have zero prices and VAT as either estimates or invitations. The model stores invitation intent in a `WeakSet` keyed by document identity. JSON serialization transfers the document fields but loses that intent.

The peer sharing schema now requires an `unpriced` boolean on revision proposals. Receipts carry the revision ID and decision. The sender reads intent from the model. The receiver validates the envelope, revision state and tender, then restores intent on the received document. A true flag requires zero unit prices and zero project VAT, with item VAT and commercial warnings absent. This required field changes the wire contract to `semio.tender.share/2`.

Review can use the invitation marker on the pending document and common base. The document whose receipt was accepted becomes the base on each device. Declining a proposal leaves the previous base in place, including its intent. Worker tasks need to carry the intent separately across structured cloning and restore it when resolving a review.

The shared JSON cases are checked independently by Ajv and the exchange receiver. Exchange tests pass proposals through JSON serialization and cover decline, accept, replay rejection and a stale proposal for a pair of revisions that differ only in intent.
