# Native retirement alias scan

Read-only scan of visible Rust and Cargo TOML files in framework, hub, extensions, teaching, company and test source roots excluded hidden cache/snapshot/ticket directories, node_modules and targets. Project and workspace metadata named as such were also checked. Root Cargo.toml and Cargo.lock had neither the old underscore crate alias nor the old hyphen package name.

During the scan the following files initially still held the old crate alias: framework job context main, job context owned source, receiving tests, and replication mutation retained typed root. The retired package manifest was initially present. The coordinator repaired these concurrently; each of the five was re-read after the scan and the four source files no longer contained the old names while the package manifest returned ENOENT. The initial result therefore is not evidence that a replica reverted a completed fix. Framework products and the remaining scanned source roots had no matches.

The scan is not an atomic repository snapshot; ongoing replica writes can occur after these observations. Included shared sources were scanned by file contents regardless of which Rust crate includes them, avoiding a package-only search. No build was started or source modified for this audit.
