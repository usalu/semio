# Replica staging files in source snapshots

Release 411 observed a sibling staging file that disappeared before seal. Both replica implementations create a sibling named `.{target}.set-{id}`; the set id is the first event's HLC, whose schema requires 13 digits, 6 digits and a lowercase origin. The snapshot previously treated this transient as an input.

The shared inventory schema now defines this exact reserved filename family. The JavaScript selection and native inventory both omit it only for non-directories; ordinary dotfiles, canonical source names, malformed suffixes and lookalikes remain eligible. The closure key includes the staging pattern so retained bases are rescanned.

The focused ticket test passed 30 assertions for schema and filter parity, real source observation, stage disappearance and a genuine source edit that forces a retry. The existing full snapshot capture retry law passed four assertions. Native inventory fixture cases now cover the real component source, staging sibling and authored lookalike; the native parity and full-capture fixture must be run with a repo binary rebuilt from the changed Rust source. No build was started. Repo limits reported nothing near or over for the three source owners.

## Regression 437

Both replica producers still use `.{target}.set-{id}`. The native inventory retains its schema validator, but the JavaScript exclusion and closure-key dependency had disappeared. Restored both from the shared schema. The focused ticket test reproduced two failures before the fix and passed afterward (2 tests, 30 assertions); no native build was started.
