# Windows dependency publication profile

Recorded 2026-12-04 07:14 CET.

The Windows x64 origin g1-m05 is still in dependencies attempt 198. Its live mirror exposes 30 publication batches covering 232 bindings, with 97 changed and 135 resumed. Across those batches, elapsed time was 71.3 minutes and the measured publication section took 68.8 minutes. The source observation and fence sections report 0.257 and 151.7 seconds respectively. These batches describe one portion of the active dependency attempt. The publication section includes both resumed and newly published paths.

Only 17 of the 30 mirrored timing records were valid JSON. All 13 invalid records reached the 400-character line cap and were cut in the native counters. The bounded stage mirror now preserves the existing typed binding profile under its established long diagnostic limit. Ordinary log lines still use the ordinary limit, and the same total byte budget applies. The regression initially failed with a Python JSON parse error. Four focused readiness tests then passed with 21 assertions, including independent parsing of the first and newest mirrored profile.

For dependency performance work, measure same-volume Source binding publication on Windows with controlled workloads for already-resumed links, changed links and existing ordinary directories. Report wall time, native fact call counts and protected-path depth for each path. The current publish path rechecks endpoint ancestry and target identity around descriptor operations. A benchmark can quantify where the calls repeat, then a smaller recheck can be evaluated against the current replacement and durability laws. The current profile totals identify publication as the expensive measured section. Its nested native timings do not establish exclusive call costs.

This change is verified in the local source and test. The mirrored Windows attempt is still running under its existing owner, and it has supplied no completed dependency or signed native Process result.
