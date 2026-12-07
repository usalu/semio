# Shell Resource Lifetime

The shell retained worker, app instances and plugin handles in refs while cleanup-only effects retired them on React effect replay. The installation effect skips a plugin already held in the loaded ref, leaving a retired handle in use. The shell now schedules one retirement after a microtask; a synchronous effect setup cancels the pending retirement. Actual unmount retires the retained resources once. The retirement callback is refreshed on render to use current dependencies.

The language-neutral cases in lifetime-cases.json exercise replay, unmount and repeated replay; the test compares the result with RxJS switchMap cancellation. The initial test run failed because the implementation was absent, as expected.
