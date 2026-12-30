# Plugin runtime manifest publication

The module-loader imported a missing manifest-publication module. No copy of that module was found in the retained managed source cuts. The caller registers a manifest only on publish, starts disposal before the asynchronous handle disposal, and releases the registry registration in a finally block after disposal. The restored owner registers at most once, forbids publication after disposal begins, releases exactly once, permits retry after registration failure, and retires a registration created during reentrant disposal.

The JSON lifecycle vectors are checked against an independent SQLite state model. The bounded repo tool test run 20261226T191721432Z-7969-oobbu9 passed four tests and 28 assertions, including reentrant closure and a throwing unregister. A static scan of relative TypeScript imports throughout PluginRuntime found no additional absent relative modules. No Vite build was started.
