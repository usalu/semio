# EN 1993 Root JSON Facet Recovery

The root JSON schema omitted the `cases` property, its required entry and three case definitions while the snapshot schema already accepted the fixture. The hash-verified retained root schema differed only by those missing pieces. Restored those pieces while preserving all current remaining content.

The exact previously failing Bun test now passes all ten assertions, run 20261211T033919267Z-63509-cesnhc. The guarded fixture reconciler restored 302 and then 33 verified missing case fields; the earlier temporarily blocked fixture was recovered when its conflict appeared. The latest full case contract still found nine fresh missing fields during ongoing replica replay (run 20261211T033939697Z-64362-9nmvwk), so global fixture stability is not established.
