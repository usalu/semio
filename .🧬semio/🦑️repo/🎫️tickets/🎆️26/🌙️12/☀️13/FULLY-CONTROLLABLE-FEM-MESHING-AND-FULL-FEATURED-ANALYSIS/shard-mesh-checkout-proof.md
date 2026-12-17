# Shard Mesh Checkout Proof

The mesh sender snapshots the conserved outer receipt immediately before acquiring its exclusive guest checkout and includes that receipt and the actual held child policy in the outcome wire format. `validate_original_mesh` checks the caller-supplied held outer input and expected actor and sequence, exact reconstructed nested input, and source spending against the child policy. A focused test covers nonzero prefix and source spending in every retained currency and fuel, and rejects changed identity or sequence. Execution is pending coordinated native Cargo access.

The input and receipt are copyable data, not capabilities. The driver must authenticate against its own held checkout, retain single-loan and sequence custody, bound work against its original semantic loan, and retain refused outcomes and actual recipient progress. This change does not implement that driver custody or a renderer bridge.

Native test attempt is blocked before compilation: the host shard belongs to the root workspace, whose member list still names the missing reserved-request Cargo manifest. The test target is semio-plugin-host-shard --lib validates_exact_nested_checkout_and_source_debit; its result remains pending.
