# Readiness Standing

Correction to the native-stage note: `standing` is not a request to execute the stage. The readiness source defines it as degraded standing retained after a failure, allowing the worker to remain ready while the failed stage and subsequent stages lack current success. Thus the ready result and the failed native refresh are consistent. The reason no new native attempt has started remains to be established.
