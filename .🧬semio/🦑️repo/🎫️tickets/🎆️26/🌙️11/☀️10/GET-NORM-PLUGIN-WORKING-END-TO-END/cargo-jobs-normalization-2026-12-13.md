# Managed Cargo Jobs Normalization

The managed Cargo ingress previously inserted `-j` after creating its session, even when the forwarded Cargo command already contained a jobs option. Cargo rejects duplicate jobs options, and the session did not see the wrapper limit when selecting preferred concurrency.

The ingress now combines a single explicit positive Cargo jobs value with the wrapper parallelism using their minimum before session creation. It recognizes `-j N`, `-jN`, `--jobs N`, and `--jobs=N`; it leaves arguments after `--` unchanged and refuses duplicate, missing, zero, negative, or malformed Cargo jobs values when the wrapper limit is set. The shared JSON vectors cover these cases.

Validation: test vectors and the Rust test were added, but the test was not run: host capacity could not admit even a standalone Cargo parser probe (2112 MB requested, 315 MB spare). The probe was cancelled while waiting; no assertion or compilation result was obtained. Full native CLI compilation may be expensive on this host.
