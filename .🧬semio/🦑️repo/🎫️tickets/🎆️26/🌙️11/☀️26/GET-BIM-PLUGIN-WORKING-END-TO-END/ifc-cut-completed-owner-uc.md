# Completed Issued Flat Cut Owner

Narrow ordinary stage uc uses the ua opening-frames postimages as its starting point. OriginalFlatOpeningCuts::completed returns its own height and opening-row span only after publication is complete; it validates the host, issued lease and revision, operation, generation, parent source and retirement state against the current context. An unbound or incomplete owner returns None. OriginalHostCutUnion now uses this check, so the public proof has an existing production consumer.

The same change corrects the ua signature mismatch by making flat_cut_source accept an immutable StepContext, consistent with the operations in its body and with the existing union caller. The authored issued-cut test covers unbound, partial, completed, wrong-host and wrong-operation cases. It does not exercise a second issued lease.

Rustfmt parsed both staged files (20261212T041718007Z-61546-k02j8b). Source SHA-256 9eafbb04d1151ca29c10ac10b4c9f226c4c76e18a565e06d58ba718b504b883a; test SHA-256 ea042d8aa51e2d0c9fe66fee69a7ace5702777ad45d0f0f12007936ad51a1825. No Cargo compile or test run was performed. An adjacent scan found no other immutable-context call to flat_cut_source; other scanned original_source_parent calls use an immutable accessor.
