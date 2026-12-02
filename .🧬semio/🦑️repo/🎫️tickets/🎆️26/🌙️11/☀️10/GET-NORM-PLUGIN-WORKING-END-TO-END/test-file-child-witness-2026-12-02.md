# Test-File Child Witness

The requested actual-child witness was not obtained. The existing launches fixture invokes the caller guard in-process and does not establish what the installed child loads or receives. The local runner constructs its Original capabilities from the checkout root and declares the nested launch before invoking the installed Repo binary. The guard checks schema validation, resolved workspace-root equality, and original argument zero before launch matching. These observations do not identify which predicate failed in the recorded run.

Capturing schema validation paths, both resolved roots, argument zero and the loaded script location inside the actual child requires an observation hook in the executing child. No suitable non-invasive hook was established during this bounded investigation. No source was changed, the guard remains strict, and no Cargo build was started.
