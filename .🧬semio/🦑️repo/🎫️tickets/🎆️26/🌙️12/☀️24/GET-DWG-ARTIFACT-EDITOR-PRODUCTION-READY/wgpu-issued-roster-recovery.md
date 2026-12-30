# WGPU issued roster import recovery

Run 20261227T032948879Z-5892-9gxxob failed due to missing WGPU issued-scope and scoped-proxy modules. Both appeared in the shared replica during investigation; no local changes were made to them. The next direct server import then exposed the missing readReceivedCutScopedPluginRosterV1 export.

The roster reader now requires the actual received cut and its exact issued control, validates the Original argv against the declared WGPU serve selection and profile, reads the cut-qualified session via the existing artifact reader, and rechecks the cut and digest before projecting the roster. It never uses an arbitrary path as authority.

The initial focused rejection test failed on the missing export in run 20261227T043540353Z-75766-2lygr5. Run 20261227T043715671Z-85575-ds3mwd passed 2 tests and 8 assertions, including unissued-cut refusal and request selection mismatches. WGPU server direct import passed in run 20261227T043724303Z-86327-nbejhv. No WGPU server or positive held-cut runtime was launched, and these checks do not prove an actual release.
