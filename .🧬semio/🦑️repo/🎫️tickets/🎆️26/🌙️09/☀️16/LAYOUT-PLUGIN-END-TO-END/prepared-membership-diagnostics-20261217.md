# Prepared membership diagnostics

The membership check now attaches bounded, deterministic differences from the arrays it already computed: missing and extra members, missing and extra exclusions, and members also explicitly excluded. The original stale Error message remains exact for the existing control flow; the existing localized prepared-output-membership-conflict key now includes the structured detail in ordinary error output. At most 16 entries of at most 160 characters are included, with an omitted count. No additional membership traversal was introduced.

The focused neutral fixture passed nine assertions, including a SQLite difference oracle, stable original error text and the entry bound. No Cargo manifests, preparation projection or managed build were changed.
