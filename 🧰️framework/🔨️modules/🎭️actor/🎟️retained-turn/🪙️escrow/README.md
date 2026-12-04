# Escrow debit validation

`decodeEscrowSnapshot` validates the SRE1 byte extent and decodes its rows. Decoding does not authenticate a publication or handback.

`planEscrowDebit` calculates fresh work, held currency, signed debit and remaining stock from supplied amounts without changing them. It checks numeric and stock bounds, but does not authenticate the amounts or authorize a debit. The journal invokes the same planner after validating its ordered reservation rows and checks each origin before committing.

`EscrowDebitJournal` reconciles ordered rows against scopes supplied by the actual issuer. The caller must bind each scope and stock to its genuine issuer, authenticate the guarded snapshot and handback, establish successor authority before calling `succeedFunded`, and confirm the issuer has relinquished an unused scope before calling `discard`. `receiveFunded` checks issuer stock before committing the snapshot and returns physical-independent fresh work, the outstanding hold, a signed issuer debit and the new stock; a negative debit returns unused held currency. `succeedFunded` checks and deducts the carried hold before transfer. Settled unreferenced scopes retire behind monotonic replay fences. The bound assumes at most one outstanding turn and one successor, plus at most two referenced origins for each of 32 rows; the product issuer must verify that assumption before integration.

The journal is not yet connected to the browser frame source or bootstrap issuer. Its bounded synchronous validation and staging allocations are not yet charged to a production Source.
