# Segmented Download Final-Write Cancellation

The shared browser segmented decoder could deliver a base64 download after cancellation arrived during its final decoded tail write. It now rechecks cancellation before closing the sink, so the existing catch aborts it instead. The regression against the actual decoder first failed in 20261210T230317174Z-54167-d1cn88 and all 15 focused WGPU tests passed after the change in 20261210T230350557Z-54869-bph4yo. The language-neutral fixture was independently checked with Python base64 and SQLite in 20261210T230350557Z-54870-mx9nk6.

This covers the base64 tail path using a controlled sink. Layout Package emits identity encoding, whose loop checks cancellation before the next producer read. The fixture does not establish a mounted browser download or end-to-end retained ChunkRope retirement.
