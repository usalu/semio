# Process3D schema source admission

The observed GraphQL 25,107 / 17,871 byte refusal in `process3d-fresh-pocket-orbital-dev.log` is the underlying cause of the enclosing Process3D crate 269,380 / 262,144 breach. It is not a stale GraphQL header or standalone GraphQL limit: `admitOnceV1` computes each read's maximum as `limits.maxSourceBytes - used + previous`, and `sourceBoundaryRefusalV1` converts that file refusal to the crate-boundary breach. No proto or native individual-limit refusal appears in this log.

The current root and its direct `include_str!` targets total 299,354 bytes. Admission stopped at the GraphQL leaf, so it did not yet read the subsequent JSON and proto leaves; removing only the observed 7,236-byte excess would be insufficient. The root owner is handling the coherent publication-owner carve. No limit or production source was changed in this audit.
