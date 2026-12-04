# Captured Node Worker Image Metadata

The closure reader startup failed before readiness because the Node loader supplied admitted physical source identities but omitted their captured image metadata. The real revision reader captures its own source at module initialization; without an image, it fell through to a physical descriptor. The loader correctly rejects opening captured mutable files, so it refused.

The Node loader now injects captured image metadata only into modules that request it. Entries derive from already verified bytes, with byte lengths for all sources and UTF-8 data text only according to the existing authorizer selective-data policy. Captured physical descriptors remain forbidden.

The ticket-local actual Node test captured the real revision reader dependency closure and observed successful worker startup. Its separate immutable descriptor case also passed (two tests, six assertions). A durable production Node loader test passed using the real owned child and an independent SQLite byte-length oracle (one test, five assertions). The tests do not constitute a full closure-read cohort or a Hub release.
