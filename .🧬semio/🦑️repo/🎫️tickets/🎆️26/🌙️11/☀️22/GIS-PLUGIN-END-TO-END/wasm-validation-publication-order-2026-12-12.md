# WASM Validation Before Publication

The generic WASM provider staged a produced package before running the owner's consumer. A failed Surface package validation could therefore leave the destination changed. The provider now completes the consumer, rechecks the live produced package, publishes through the same managed destination, and rechecks again before returning the consumer result. Editor and Actor consumers only recheck the scoped produced package; Surface validates the scoped files. None requires the destination first. The retained renderer already validates before staging.

The focused regression failed before the ordering helper existed and passed two cases afterward, checking consumer and pre-publication recheck failures leave publication uncalled and that a successful result follows publication and final recheck. The policy passed Bun TypeScript transpilation. No browser, build or service was started for this change. An active managed Surface plan captured before this edit retains its older sealed implementation.

The repository's graph-free `test-file` runner also passed all four selected files at 11:17 UTC. The six passing cases covered WASM policy, publication ordering, retained-tool behavior and the Terrain picker Pack transport. Each source file executed through its declared Bun runner.

## Generic Owner Publication Route

The Surface project manifest binds the named WASM target to the owner script and its package consumer. The owner script consumes the exact produced package with the Surface browser suite and checks the package lease. The repository publisher rechecks bytes before and after the product store write. Calling the owner script directly from its working directory fails immediately with `Original parent Script process invocation required`. The prototype receipt names the owner and six files without byte hashes. A valid refresh needs parent task admission through the named project target and product store publication. This rules out a manual copy of the retained package as evidence of a generic refresh.
