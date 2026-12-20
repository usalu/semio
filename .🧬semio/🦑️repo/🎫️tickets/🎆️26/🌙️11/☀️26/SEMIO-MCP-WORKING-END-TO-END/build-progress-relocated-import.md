# Build Progress Relocated Import

Five Note prerequisite targets failed with the same missing process-progress specifier during implementation closure work. Both the facade and its real owner exist at the expected relative location in the live checkout and held `8c2be282d07d` snapshot. The build-text owner used a synchronous `createRequire(import.meta.url)` for that specifier. The log did not print the actual require stack, so it does not by itself prove which relocated owner made the call.

A focused actual Bun bundle of the live build-text module reproduced the exact missing specifier when loaded away from its source directory and `sayBuildV1` was invoked. The build-text owner now statically imports the existing `sayV1` facade, retaining the synchronous API and shared progress sink. The facade's top-level imports lead to process catalog, error and outcome owners; adjacent repo text owners already use the same static import. No admission or custody behavior was changed.

The relocated bundle test passed after failing before the change. A second focused test loaded the real progress owner and verified the bilingual catalog event reaches its existing sink. Together they passed two tests and four assertions. No full implementation bundle or stock Note retry was launched here; those remain the decisive integration check.
