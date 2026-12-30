# Incremental command page recovery

Coordinator restored the exact helper from g1-m16 using exclusive creation after matching the ingress root SHA-256 5cb01b55e93d42300c076b2ee74a1c85d65a2d3fd9cdf7277836ae66af7080f4. Recovered helper SHA-256 2ad15a46f83287cded15e5ca3977aaa851203578fea1d9d459f2ed3bdde422b6. It uses semio_framework_value::RetainedCloneRef, which is re-exported by that crate.

The existing test fixture was absent on g1-m16, g1-m08 and g1-server; created neutral test vectors for page size 4096, source length 377, cancellation after 0, 1, 8 and 16 turns. An independent JavaScript model passed cancellation and completed-copy examples. Rust compilation and ingress unit tests were not run by this worker.
