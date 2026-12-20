# List Delta View Repair

The retained list editor's canonical mutation-diff dependency lacked ListDeltaView. Restored its borrowed row, key, patch and positional accessors and generated their implementation for each list_delta! type. The existing dependency and lockfile already cover the owner.

A Rust unit law checks all four edit categories against a neutral vector. JavaScript independently reproduced that vector. Pinned nightly rustfmt parsed the changed source and test, then reported existing formatting differences. Rust compilation and the unit law remain pending.
