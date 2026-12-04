# Scheduler Executable Detachment

Cargo may hard-link the emitted scheduler executable to its dependency artifact, while receipt custody requires one link. Admission imported a missing detachment export, preventing repo startup. The scheduler now copies linked regular executables to an exclusively created same-directory file, preserves permissions, checks the original identity, and atomically renames the copy before source proof and receipt capture. Singular files are unchanged; symlinks and non-files are rejected.

The scheduler suite passes all 12 tests through repo tools exec, including a fixture-driven hard-link custody regression with a SQLite comparison oracle. The initial repo startup failed on the missing export; startup and the suite succeeded after the repair. Windows behavior was not exercised on this macOS host.
