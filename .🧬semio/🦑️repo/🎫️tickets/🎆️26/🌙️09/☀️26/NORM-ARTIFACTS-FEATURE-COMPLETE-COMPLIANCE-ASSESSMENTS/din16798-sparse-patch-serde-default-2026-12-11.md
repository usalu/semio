# DIN 16798 Sparse Patch Default Metadata

The native test-support compilation rejected both optional-record patch declarations because their `value` derive had a struct default while their conditional Serde attributes did not. Added Serde default to the zone and ventilation patch invocations; the existing sparse patch default and optional record semantics remain unchanged.

A source-level metadata check passed both declarations, the independent generic mutation witness passed 132 mutation/inverse handlers and four replace/absent cases (run 20261211T040207884Z-8304-fa4a8i), and strict limits passed. Native compilation with test support remains the integration check.
