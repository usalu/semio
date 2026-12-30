# Compiler writer request custody

The managed Architect retry 20261229T114811943Z-41139-796cxy failed in the first shared headroom probe because the admission-only `repeats` object was spread into the closed writer request. The live schema briefly permitted that key; the writer contract does not need it. The caller now passes only version, wait, and mode to each writer custody, while retaining repeats for headroom admission. WriterRequest remains closed.

The shared admission regression supplies a repeat tracker, forces a failed probe, verifies exclusive recovery, and verifies shared body custody. It also checks that a direct writer request with repeats is rejected. With the closed schema and old caller the test reproduced the error (repo run 20261229T115505029Z-56769-brxxze); after projection it passed with the existing shared tests, 2 tests and 18 assertions (repo run 20261229T115539502Z-58134-k0nyhv). This is focused coverage, not an Architect build.

The managed `repo test-file` red run 20261229T115244023Z-50995-84ko63 also reproduced the failure on snapshot 715b06fb9f66 before the caller fix; it finished after the live source changed and therefore does not describe the corrected source.

## Repeat tracker in component builds

Managed descriptor retry 20261229T115548062Z-58569-sfdikn passed writer request validation, then failed because the component driver supplied boolean true as the repeat tracker. Its scheduler, Cargo inputs, stage and compile capacity writers now receive a real tracker shared with model publication and retained across component storage retries. The caller contract test failed before correction (20261229T115929054Z-66571-izd12o). The corrected caller and room tests passed 7 tests and 74 assertions (20261229T120118673Z-69846-lv5c6z); room behavior is compared to the independent Python model, including grant, polling and exhausted retry accounting.
