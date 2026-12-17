# Unit Cache Uploader Import

The wrapper imported `processAliveV1` from the fleet uploader even though that module no longer exports it. Its sole use constructed a `parent` option that the current `drainUploadsV1` signature and implementation do not consume. The uploader is instead detached and spool-owned; its lock and restart behavior remain in the uploader owner. The wrapper now passes only its actual supported options.

An actual wrapper-import test reproduced the missing-export failure before the repair and passes after it. Its language-neutral spawn fixture is independently checked with SQLite. No heavy build or live upload was run.
