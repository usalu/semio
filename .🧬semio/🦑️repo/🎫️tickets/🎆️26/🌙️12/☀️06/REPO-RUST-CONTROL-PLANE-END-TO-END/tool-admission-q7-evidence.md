# Native Tool Admission Fixture Evidence

Run 20261216T224758517Z-87301-8bx92p compiled the live admission module against q7-emitted dependency archives using pinned nightly and the macOS 26.5 SDK. The ticket harness exercised declared_request and admitted_here on all 11 rustc rows of the shared language-neutral capacity fixture; all passed. It did not run Cargo. The source change had already landed, so no baseline failure was observed. The probe verifies .semio-key hashes and transitive metadata closure and rechecks file identities.

The maintained admission module tests passed 4 of 4 in run 20261216T224938701Z-89236-f4n20a using rustc --test and the same retained archives. The harness stubs tool_capture::valid_probe, so it does not validate capture policy. An initial run detected incorrect fixture include paths, which the owner corrected before the passing run.
