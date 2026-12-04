# Dev CAD graph handover progress

The Dev CAD startup reports that generation PID 42831 is still reading a graph slice and also appends a quiet-worker timer. The older service authenticated one in-flight plan. Its worker PID 3265 remained active, and the separate Puzzle generator reported graph inventory rising to 700 of 766 owners. The waiting Dev request has no worker of its own during that transition.

The slice pool already sends a typed predecessor decision while it waits for an older generation. The host now clears the quiet-worker timer on that decision, as it does for a worker queue and a memory-guard hold. The normal quiet notice still appears when the current request reaches its own reservation or worker phase and crosses the existing quiet bound. The change only corrects evidence sent to clients.

The independent SQLite clock test showed the false notice before the fix and passed afterward with 13 assertions. The bilingual service-wire test also passed with 12 assertions. It exercises queue traffic, predecessor frames over a full quiet window, and a real quiet notice after the predecessor clears. Scoped diff validation passed. The current running Dev request was created before this change and its log still shows the earlier behavior.

Dev CAD remains alive and port 6020 still refuses connections. Native Stdio has emitted 765 artifact records covering 283 distinct package, target, and profile keys across retries. The live reservation sample confirms its own rebooking request is 1,536 MiB. The pressure decision remains host swap and compressed memory, with the old terminal commentary identifying the run’s own held footprint without counting a second copy of its grant. No named registration test has run yet.
