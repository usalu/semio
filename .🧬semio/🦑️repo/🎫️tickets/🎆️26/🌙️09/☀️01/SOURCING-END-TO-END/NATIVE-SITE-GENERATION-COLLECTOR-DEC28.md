# Native site generation collector

The native site invocation now issues separate collectors for artifact producer rosters. Each collector records only live publication proofs under the original invocation. Producers must report every declared output exactly once. Failed producers poison their collector; overlapping rosters and concurrent production during held reading are refused.

Exact group reading and support subset reading use the repository generation matcher against held reader file digests and byte lengths, including the publication manifest. Both recheck the held group before and after the consumer. The distribution owner validates separate collector identity and its support roster.

Validation: the focused light Bun test passed four cases and 17 assertions, covering exact and subset acceptance, extra members, replaced publication bytes, and missing reports. The initial repo test-file request waited without progress and was cancelled; blocker g1-m06-353 records the missing sealed graph and dispatch friction.
