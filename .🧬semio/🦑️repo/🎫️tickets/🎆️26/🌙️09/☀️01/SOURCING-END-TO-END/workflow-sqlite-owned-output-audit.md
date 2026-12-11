# Workflow SQLite owned-output audit

The Workflow SQLite snapshot test companion used obsolete direct-return signatures for five native decode, four native encode, two erased export, and two erased import call sites. It now supplies the required owned output slots. The erased helper follows the native caller failure custody policy and preserves the existing independent SQLite oracle and neutral fixture assertions. File transport calls were unchanged.

A source-level call inventory verified all thirteen call sites use the owned slots. A managed rustfmt syntax check was requested but waited behind higher-priority capacity reservations and was canceled; no compile or runtime test was run. A subsequent admitted native test run remains necessary to verify types and behavior.
