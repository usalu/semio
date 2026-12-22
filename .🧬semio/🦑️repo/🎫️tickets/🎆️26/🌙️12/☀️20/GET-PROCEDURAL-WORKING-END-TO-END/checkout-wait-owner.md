# Checkout Replica Wait Owner

The current replica reader imports CheckoutWaitFactsV1 and the worker imports checkoutWaitReporterV1 from a missing wait module. The live callback supplies waitedMilliseconds, leftMilliseconds and detail; the worker supplies a sink and optional clock. No exact file was found in local sealed cuts, git history or sampled peers m03/m04/m10/m16/m17.

A new schema-driven owner implements those two contracts, with bounded sanitized detail, bilingual progress, rate-limited repeated detail, immediate changed detail and clock rollback recovery. It does not change replica cut checks, wait duration, refusal or cancellation. A language-neutral fixture is checked by Ajv, with an independent SQLite scheduling oracle. The test failed first on the missing module (20261221T015238332Z-60982-kmuq53), then passed 16 assertions (20261221T015301234Z-61861-ttuknw). The real worker imports successfully after the separate lag owner repair (20261221T015313635Z-62278-fxoeit).

Created under checkout-test/🧭️replica/🕰️wait: 🟦️.ts, 🧬️schema/🔣️.json, 🧪️tests/🔣️.json, 🧪️tests/🟦️.test.ts. This was authored from current consumers and policy, not recovered peer bytes.
