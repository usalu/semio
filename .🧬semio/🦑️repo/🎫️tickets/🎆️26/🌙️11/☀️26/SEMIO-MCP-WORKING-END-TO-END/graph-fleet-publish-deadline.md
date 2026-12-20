# Graph Fleet Publication Deadline

`SEMIO_FLEET_GRAPH=off` is the supported per-process switch that makes `graphFleetSettingsV1` return no fleet client, so selected graph exchange and its publication are skipped. It must be set on a new command; it cannot change the environment of the running one. `SEMIO_GRAPH_FLEET_READ=off` only disables fleet prefetch reads.

The observed selected exchange waited over 100 seconds while publishing the optional side effect. Its existing bound handled memory and cancellation but had no overall elapsed-time limit. The schema now gives publication 30 seconds; an armed timer aborts its existing signal even when no memory ceiling is configured. The normal publication paths pass the signal into graph flushing, filesystem reads and fleet requests; cancellation leaves the local sealed result under the existing selected-exchange handling. This is a cooperative deadline rather than a guarantee against code that ignores its signal.

A neutral time vector and independent SQLite predicate failed before the change and passed afterward. A timer test checks abort delivery while idle; publication bound, selected-generation and actual load-attempt suites passed 40 tests and 267 assertions. No second compiler run was started.
