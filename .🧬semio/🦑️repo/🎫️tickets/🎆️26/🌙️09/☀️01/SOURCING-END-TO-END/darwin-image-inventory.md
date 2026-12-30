# Darwin host image inventory

Run `20261229T113905097Z-88263-sar8wp` encountered `hdiutil: info: cannot find IO media` ahead of its plist during host container identity observation. A subsequent direct read returned a complete clean plist. The inventory owner treats this notice as evidence of a torn concurrent snapshot, rejects it and retries with the schema's bounded backoff; it does not strip the notice and accept the snapshot.

The host identity reader now uses that existing owner for both observations. The APFS container and volume admission, mounted-image exclusion, comparison of both observations and physical directory checks still run. The targeted identity test covers a transient warning, persistent warning, mounted host image and changed identity alongside the clean observation.

`SEMIO_LANGUAGE=en repo tools exec --light bun -- test './🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️host/🪪️identity/🧪️tests/🟦️.test.ts'` passed five tests with 33 assertions. Managed test-file run `20261229T122519781Z-66354-qlol93`, containing the identity and live tests, was cancelled after 300874 ms (exit 130, signal 2) without a test verdict. Snapshot capture took 75.73 seconds and the runner reached scheduling the two files before cancellation.
