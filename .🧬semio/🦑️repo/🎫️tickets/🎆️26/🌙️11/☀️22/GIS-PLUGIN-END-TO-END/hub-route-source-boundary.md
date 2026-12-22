# Hub Route Source Boundary

The signed Hub source admission failed at 269060 bytes against the 262144-byte document-routes limit. The canonical pair and blob route family is now its own `semio-hub-pair-blob-routes` package, directly owning the original unchanged 10544-byte route source. The router imports the five existing handlers from this package; workspace and lock edges were updated. Removing that file from the failing measured cut leaves an estimated 258516 bytes, subject to the next complete admission scan. No source limit was changed.

The neutral Python TOML route and dependency check failed before the split (20261220T175803222Z-125-6xsspn) and passed afterward (20261220T175843537Z-2969-ts68wo). Bun TOML independently confirmed exact lock dependencies and manifest path resolution (20261220T175857760Z-4036-x9rhaj). The coordinator owns signed Cargo verification; no duplicate Cargo was launched.
