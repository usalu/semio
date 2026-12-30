# Norm panels compile corrections

The retained release cut reported two errors in `semio-s-plugin-norm-app-surface-panels`. The live node contract passed a fifth argument to the four-argument `viewport_nodes`; the live viewport toolbar used an `Option<String>` as a boolean. The live sources now use the four-argument call and `frame.is_some()`. The retained cut was not modified.

The current callee and both corrected live lines were inspected. No new build was started while the release build was running.
The compiled candidate had progressed past the former storage gate and into its second model batch. The live call-site corrections are present before the next capture. A fresh five-model release command was submitted with a 1,536 MB initial host reservation and a limit of three Cargo jobs. It is governed by the same host and compiler storage policies. The old immutable cut is retained as diagnostic evidence while its remaining compiler work settles.

