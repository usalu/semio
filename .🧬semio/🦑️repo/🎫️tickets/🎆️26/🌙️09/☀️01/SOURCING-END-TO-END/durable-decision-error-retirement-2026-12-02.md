# Durable Decision Error Retirement

`DurableOwnedGroupDecisionError` now implements the defining controlled retirement contract. Codec errors transfer their original `String` into its native retirement seed. Retirement errors transfer the original `ValueError` to its own seed, including its owned diagnostic text. The testing-only Preparation error follows the same path. Payload-free variants use an empty nonallocating String seed.

A focused durable-group library law covers a payload-free error, an owned Codec diagnostic and an owned ValueError diagnostic. It checks zero-Work denial, eventual terminal emptiness and a physical balance including both original String capacity and retirement backing. The coordinated native check is pending.
