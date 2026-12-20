# Lease Timeout Holder Recovery

The live native retry encountered a missing `leaseTimeoutHolderOfV1` export. The lease owner had a stale re-export from the order module, while a lazily loaded compiler-birth diagnostic actually consumed that symbol. An initial ordinary search missed the ignored compiler directory; a no-ignore search found the caller.

The lease owner now defines the requested diagnostic by consulting the existing registered holder first and then `leaseUnpublishedHolderV1`, the existing bounded queue-ticket and open-file observer. This preserves the caller's three named holder sources without changing lease acquisition, retirement or custody. The typed timeout remains unchanged.

The actual barrel import failed before the definition and then passed one test and seven assertions. The exact lazy compiler-holder module loaded and its bilingual refusal test passed one test and six assertions. The existing queue-holder fixture passed against its independent Python oracle: one test and two assertions. Stock native launch remains the integration verification.
