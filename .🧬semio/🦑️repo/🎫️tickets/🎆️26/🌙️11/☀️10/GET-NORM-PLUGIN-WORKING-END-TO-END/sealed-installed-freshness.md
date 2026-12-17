# Sealed installed package freshness

The sealed promotion fast path used source-tree stamps only. A capture recorded before installation could therefore remain fresh after the package appeared, although the loader rejected its `installed:…@absent` observation. Promotion now checks those captured import observations with the loader's ancestor `node_modules` presence rule, including before adopting a peer's timestamped capture. The loader guard remains in force.

The focused installed-drift suite reproduced the old `fresh` result and passes after the change: three tests, 30 assertions. Its fixture confirms the installed subpath resolves using the runtime's native module resolver.

The change addresses captured absent-to-present observations. Version changes, removal of a previously present package, and lazy subpaths that remain unresolvable after their package directory appears have distinct existing semantics and are not addressed. A nontransient blocked record remains source-tree based and can suppress a retry independently of this freshness check.
