# Compiler Scheduler Output and Receipt Inspection

The live gateway command could not load native admission after it imported a missing scheduler output module and two missing scheduler receipt exports. The previous inline Cargo reader documented the required executable and diagnostic extraction, and the existing receipt schema supplies executable count and field limits.

The production reader now consumes both child streams concurrently through the bounded UTF-8 frame reader, retains only valid bounded executable rows and diagnostics, and distinguishes receipt overflow. Inspection uses the existing receipt schema, compiler identity, admitted input digests, physical executable stamps, and executable source proof. It reports a bounded reason when it cannot reuse a receipt.

The capture fixture initially failed on the missing production import. Capture and scheduler receipt suites passed all 15 tests and 75 assertions after the repair in `20261220T100728628Z-87029-nue5sq`. The current native admission module loaded in `20261220T100656211Z-85783-lko74d`. The genuine gateway then passed the loading stage and reacquired its retained publication in run `20261220T100539966Z-83452-1o9bon`.
