# CAD pane commands address an exact window instance

A command carrying an explicit open window instance previously compared its pane kind with the invoking pane. When two Building windows were open, a command naming the other window could pass that comparison and write to the invoking window. An unknown qualified address ending with a known pane suffix could also be accepted as a pane alias.

CAD now checks that a window instance address matches the invoking instance. An explicit window: address must name an open window. A pane surface alias still resolves to its pane kind and must match the invoking pane. The existing camera and sun commands all use this dispatch path.

The shared fixture covers seven cases, including exact qualified and bare instance IDs, a valid pane surface, a foreign same-kind instance in both forms, a foreign different-kind instance, and a missing qualified instance whose suffix is a valid pane. A ticket verifier computed the same outcomes with SQLite. Scoped diff validation passed. The native view-model law now dispatches toggleSun with both Building windows open and checks the actual mutation ownership. The Rust execution and browser verdicts are still pending. The registered Rust parser probe is queued under ordinary tool capacity.

New owner PID 26109 holds the exact native pane scope. It includes the source-law test, dispatch fixture and portable address fixture in its tracked evidence. The previous owner PID 54318 was still an idle waiter with no Cargo log or child. It retired with status 130 after the successor was armed. PID 26109 retains the Component dependency before taking a fresh source cut.

The original Dev CAD process remains live, with the current source inventory above 135,000 observations. Port 6020 still refuses TCP. Component preflight and original authenticated Hub still own their active work, and the fresh Hub and Stdio retries remain armed.
