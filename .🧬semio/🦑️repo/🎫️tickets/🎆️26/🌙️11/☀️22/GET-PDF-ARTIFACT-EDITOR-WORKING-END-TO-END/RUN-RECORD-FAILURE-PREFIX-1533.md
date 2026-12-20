# Bounded Failure Prefix Recovery

Installer run `20261220T153034528Z-732-ae5ack` failed because the test-rust caller referenced a missing run-record helper. Authenticated g1-m17 and g1-m13 agreed on owner SHA `05b8ef37ddb729dd58243c4f721ffe7d33df6b65826b67ff51a145bb624d4218`; the live and peer schema agree on the existing 16,777,216-byte `failureScanBytes` limit. Restored only the exact peer helper and its existing fixture-driven Rust regression, preserving stream forwarding and the original bounded prefix.

The authored fixture was already present. The test was restored while the helper was absent before restoring the helper. An independent SQLite `substr` oracle verified the fixture and policy boundary in run `20261220T153327449Z-6389-g244au`. The focused Rust test was not launched to avoid competing with the active managed product and installer; the next installer will compile the caller. The test-rust command and scheduler were not edited.
