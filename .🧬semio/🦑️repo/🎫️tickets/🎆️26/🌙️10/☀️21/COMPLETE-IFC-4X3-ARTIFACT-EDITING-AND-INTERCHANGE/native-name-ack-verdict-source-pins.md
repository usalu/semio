Native ACK verdict source pins

- 📬️ready-patches-and-publication-acks/🦀️.rs: before 6e79cd27bce8ae2f681eeb40987434ea1bbedbeb068c1d03e5b471f2e4827295, after c7ab775da541242a507fb5c30d46e9ac776a95402243da4c7a59ffe001900bcb
- 🧪️tests/🔬️unit/🔔️obsolete-feedback-acks-and-reservation-cap/🦀️.rs: before 3eb69b94043fc137c415708bd3091bd900f88caa79e9204a0588046f3352ad53, after c00bcb720087e5c5a35604699c14332b2fd8a742b730ba27e65a5808b4099c21
- 🦀️.rs: before 42846b45aa8febbfdab05b18a944b53945b07b1e3720a96d33e1fb6630687fd4, after a97b74534d342ce2d2bae982f33a61080fba907fc4f51a65ccfd2853cdac32a8

Owned ACK verdict separates retryable, obsolete and advanced while the existing bool consumer still treats obsolete as completed. The owner regression uses the real published ACK fixture but has not been run or compiled. No donor or activation authority is added.

The state-changing method is named mark_published_ack_with_verdict to make its mutation explicit.

Validation: source and neutral tests passed 2 tests, 24 assertions (20261229T145134840Z-20186-yxxfxx). Independent tree-sitter Rust parsing of all three changed files passed with no errors (20261229T145106163Z-17385-2cb93f). repo limits reported zero over-limit findings and two near limits for the reactor test compile unit. Native owner regression has not been compiled or run; no heavy native build was launched.
