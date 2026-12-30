# Native WFC proof-of-concept candidate

`wfc-native-poc/` contains a small executable entrypoint using the existing WFC foundation and kernel crates. It constructs an 8×8 graph from the checkerboard model authored in the engine beam-search tests and calls production `beam_search`; it is a terminal demonstration, not the five-artifact browser app, and has not been compiled or run.

The narrow kernel still has framework and OS-kernel dependencies. A check under `.cache/b/r/m/u` found no matching kernel/foundation `.rlib`. An offline lockfile generation request through `repo tools exec --light cargo` required 2,112 MB; the capacity service reported no spare memory and older graph work ahead. The request was cancelled while waiting to avoid competing with the active browser build. No lockfile or binary was produced, and there is no behavioral proof yet.

Once capacity is available, the normal admitted route must first generate the lockfile offline, then build with `--locked --offline` through `repo tools exec cargo`; place its target output under the ticket’s `🗑️generated` directory and run the resulting binary. Its source and declared dependencies remain subject to current shared-tree changes and must be checked against the captured build input before relying on it.
