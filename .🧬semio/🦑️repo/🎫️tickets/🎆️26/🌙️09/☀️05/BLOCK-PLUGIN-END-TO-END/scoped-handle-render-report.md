# Scoped handle rendering

Owner-indexed catalog rows resolve color and scale by node kind, falling back to ambient rows; default wires fall back per field. Scene rendering, link compatibility and creation, and fill capture use the owner. Retirement drains rows and owner keys incrementally. Omitted catalogs retain prior content; empty arrays clear both handle indexes.

The source-extraction probe (`scoped-handle-probe.py`) passed in run `20261228T120050519Z-190-dh9wkc`. It compiles actual ingestion, color lookup, wire lookup and brush matching with minimal stubs for JSON values, color parsing and rule matching. It is not a full framework test. A native `repo test-rust` request timed out after 300 seconds waiting for the runner; the framework regression and one-fuel retirement regression require a native run.
