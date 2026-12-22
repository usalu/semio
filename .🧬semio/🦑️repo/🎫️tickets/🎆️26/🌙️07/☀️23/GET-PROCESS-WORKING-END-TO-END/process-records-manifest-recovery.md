# Process Records Manifest Recovery

The document-records source reexports measure-records and the records machine/catalog source reexports machine-recipes, but both corresponding workspace dependency declarations were missing from the owning manifests. The split source crates and their Process3D workspace definitions were still present. Restored only those two dependency declarations; no source or lock changed.

The Hub, Process3D and four Process extension locks each already include both exact package edges. Independent TOML checks verified all six in run `20261220T164441364Z-23819-gdyv2v`. `repo limits 🌎️hub/Cargo.toml` passed with no findings, although the fleet memory records were unavailable. The foreground run supplies subsequent compiler verification.
