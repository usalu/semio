# Fleet artifact completeness

A successful remote Cargo exit could publish a digest-verified subset of the requested Wasm components. The worker checked for any matching Wasm file. A two-package report with one requested artifact and an unrelated dependency returned exit 0. The worker regression reproduced that behavior in `20261229T133720089Z-94097-na5q0j`.

The worker now requires an independently named Wasm destination from every selected package before publishing the Wasm set. Cargo package IDs identify owners, including packages with custom library filenames. Repeated reports from one package count once. The worker refuses a destination claimed by different packages, including when both packages also report their own files. An incomplete carried-source build returns an artifact fault and the Cargo log so the requester can diagnose the failure. It publishes no partial Wasm set.

The ordinary build, artifact corpus, and carried-source suites passed 33 tests and 229 assertions in `20261229T134848259Z-52169-lxe8pn`. The shared JSON vectors are checked against the independent Python oracle and cover a destination reported by two packages. The worker cases cover an incomplete selected set, a complete set with a custom library filename, and retention of the carried Cargo log on failure. The cross-package overwrite regression reproduced the false success in `20261229T134809296Z-48787-vjwg31` before the worker check was added.

This verifies the worker and local artifact contract in the current source. The running fleet request has yet to confirm live worker admission and fresh component links.
