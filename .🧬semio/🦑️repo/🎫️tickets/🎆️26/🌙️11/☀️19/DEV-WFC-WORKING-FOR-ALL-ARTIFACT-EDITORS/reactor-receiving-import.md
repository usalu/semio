# Reactor Receiving Import

The existing job context now explicitly reexports four receiving drivers and recipients, and reactor I/O imports them from the already-declared job facade. No Cargo edge or lock changes were needed. `repo limits` reported no over-limit findings and one near warning for reactor-jobs test lines (3246/4000). Rust compilation was not run.

The later guest build showed that the context package uses an explicit intermediate facade, not the step root directly. That facade now forwards the same four names. Static inspection confirmed every mounted root and reexport in the chain; scoped repo limits reported zero findings. No Rust compilation was run.
