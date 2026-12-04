# Linux Slice Recovery

Ubuntu 24.04 WSL passed the existing physical-child slice recovery probe through the native Repo launcher in a private mount namespace using the retained overlay. The probe exercised one restart after an exit without a terminal reply, recovered the graph from the physical spool on the second attempt, then exhausted the three-attempt restart budget. All five reservations were released, all five actual child processes exited, and the spool was removed. Exit code: 0. No dependencies were installed or built.

The focused restart suite passed on Ubuntu: 11 tests and 53 assertions. The retained overlay mounted the already-installed Ajv and its pure JavaScript dependencies read-only; no installation occurred. The orphan lifecycle suite passed four tests and 12 assertions, with its Windows-only native process comparison skipped as expected. The first combined run could not resolve Ajv before the read-only bindings were supplied; its orphan cases did run successfully.
