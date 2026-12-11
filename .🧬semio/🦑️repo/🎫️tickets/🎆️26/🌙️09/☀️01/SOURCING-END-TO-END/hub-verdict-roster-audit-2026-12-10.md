# Hub Verdict Roster Verification

The continuation previously carried a duplicate roster and accepted additional passing steps, reordered steps, and missing evidence on non-generation rows. It now reads the same `journey-hub-step-roster.json` as the TypeScript artifact verifier, validates its shape and uniqueness, and requires exactly the ordered per-language steps, passing object evidence, and the authenticated generation at the named generation step. Existing owner log, process, listener and custody checks were not changed.

The bilingual case matrix covers complete, missing, failed, duplicate, extra, reordered, wrong-language, missing-evidence and wrong-generation rows. SQLite JSON queries independently establish the expected results. The new cases failed against the original verifier; all eight Python continuation tests passed after the change, and all eight TypeScript roster tests passed using repo-managed light tools. No Hub or browser was launched.

`hub-continuation.py` still relies on `ps`, `lsof`, POSIX process groups and platform-specific executable inspection; it is not a native Windows process route. The separate retained lifecycle uses the portable owned-execution API, but replacing the continuation supervision and custody checks requires a dedicated change and real platform validation.
