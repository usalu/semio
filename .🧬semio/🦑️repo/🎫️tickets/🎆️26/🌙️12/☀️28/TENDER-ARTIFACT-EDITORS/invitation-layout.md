# Unpriced Tender Layout invitations

The Tender Layout snapshot now records invitation mode in a schema-backed `s.tender.layout.unpriced` data field. Invitations show a locked heading in English or German and retain quantities, units, descriptions, and editable graphic frames. They omit price, currency, amount, VAT, and total stories. The embedded Tendering document is verified as unpriced and the reader rejects additional source fields.

The reader reports invitation mode separately from the editable Tendering document. Preserve and reflow keep that mode and reject pricing, tax, and commercial-warning changes. A regular Layout with zero values continues to show its pricing fields.

The regression tests initially failed in all four cases. After implementation, all 36 tests in the invitation, native-page, graphic, fit, flow, commercial, order, and position VAT suites passed. The invitation test and its imports also passed strict TypeScript checking. Ajv independently validates the marker against the new schema.
