# Channel source conformance

The channel pin is 29. The framework publication receipt schema had a stale const 28 and was absent from the framework package contribution. It now declares 29 and is registered as one maintained literal. The current-channel witness capability fixture had three stale 28 values; these now match the pin, while its 26 hostile vector remains unchanged. Its description now refers to the current channel.

Before the changes, focused Bun tests failed on the admitted witness and independent Ajv receipt validation. After the changes both files passed: 13 tests, 96 assertions. The receipt test also checks that the preceding channel is rejected by both the wire decoder and independent Ajv. The existing JSON fixture serves as the language-independent witness law and is consumed by Rust tests as well as Bun.

The exact read-only source census returned pin 29 and no findings (run 20261229T171535442Z-67025-6niyyv).
