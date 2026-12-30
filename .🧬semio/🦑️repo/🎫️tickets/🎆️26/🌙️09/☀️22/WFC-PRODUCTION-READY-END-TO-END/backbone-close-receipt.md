# Backbone close receipt missing owner

`📨️worker-messages/🟦️.ts` imports missing `🛑️close-receipt/🟦️.ts` for `ClosePreparationV1` and `CloseReceiptV1`. `🧱️worker-wire/🟦️.ts` also imports runtime `parseCloseWireV1` and dispatches `prepareClose` and `closeReceipt`. Those are the only occurrences of the message kinds found in the framework; no schema, producer or consumer defines their fields. The owner was also missing on g1-m21, g1-m22 and g1-m17; g1-m13 was unreachable.

No parser or placeholder was invented: the author of the shared change needs to land the matching schema-backed owner and its tests. The release remains blocked until that source is available.

The energy ticket audit describes the intended identity and statuses but does not contain the authored schema, fixture, decoder, exact property names or validation limits. Its ticket folder and local retained snapshots were checked; no matching source was found. The narrative does not establish a complete closed wire contract.

The schema-backed close-receipt owner and tests subsequently appeared through concurrent work. Its focused Bun suite passed: 2 tests, 30 assertions, including independent Ajv validation and worker-wire round trips and malformed-message rejection.
