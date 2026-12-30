# SIA set offer export

`prepareSiaBid(document, "sia.zip")` validates the CHF offer, packages one CRBX per effective VAT rate, and reopens the set to verify the whole tender. Each CRBX uses the existing IfA18 offer encoding, including an explicit `A` price status for zero. Estimate export continues to use estimate price statuses.

`readSiaSet` can await a verifier for each checked CRBX before applying or reporting its amount revisions. The verifier receives the projected tender, the original member bytes, and the reconciled tender.

The JSON fixture covers one-rate and mixed-rate offers, inherited and explicit VAT, zero VAT, signed amounts, and explicit zero prices. The tests use fflate to independently extract outer and nested ZIP files and verify their IfA18 records. The scoped strict TypeScript check and all 28 focused SIA tests passed.
