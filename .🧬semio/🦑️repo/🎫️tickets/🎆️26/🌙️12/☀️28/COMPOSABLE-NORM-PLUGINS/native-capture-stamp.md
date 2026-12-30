# Native capture stamping

The native gate referenced a private `capturePrefix` from a different module, causing a runtime reference error after a successful mounted proof. The capture module now formats the evidence, and the gate uses that formatter so the producer and reader share one protocol prefix.

The focused Bun regression checks the literal wire prefix and JSON output and reads the stamped evidence back. Before implementation, run `20261229T174256856Z-35402-p7emnf` failed because the formatter did not exist. After implementation, run `20261229T174310295Z-35866-vq5ubv` passed all three capture tests. The mounted acceptance itself was not rerun because release and acceptance jobs were active.
