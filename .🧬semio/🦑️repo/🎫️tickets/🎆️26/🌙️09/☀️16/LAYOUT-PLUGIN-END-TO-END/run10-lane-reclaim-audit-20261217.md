# Run 10 idle lane reclaim audit

No documented CLI was found that names one specific lane or restricts collection to idle lanes alone. The Rust-area route of repo cache gc invokes collectRustImageV1: it first performs native Cargo collection and incremental-session collection and only then considers idle lanes. The unit-cache operator gc is also a broad collector. Neither satisfies the requested restriction against dropping global unit-cache objects, so no exact command for that restriction is established. The CLI's rust route also requires its configured native publication to be witnessed as mounted; this audit did not establish that it would target the separate private volume.

The internal collectIdleLanesV1 orders lane candidates and avoids live lanes, restart holds, active compiler lanes and unresolved custody. removeIdleLaneV1 takes a lane claim, rechecks its live marker and publishes retained binding evidence and owned receipts before removal. This is an internal API, not an operator command, and invoking it directly would bypass the requested governed CLI and its actual storage/admission context. The prior candidate's name alone is not proof of current inactivity.

No process, file, lane or cache was modified, no recursive size census was made, and no build or collector was started.
