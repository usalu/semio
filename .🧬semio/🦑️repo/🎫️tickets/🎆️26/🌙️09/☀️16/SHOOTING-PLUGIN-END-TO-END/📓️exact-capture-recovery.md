# Exact Capture Recovery

Installer 43251 reported a generic incomplete capture after kernels promoted. The trampoline emits that same message when a selected exact receipt or partition fails, so the log does not identify a held file or hole. Live promotion had lost the exact source writer while the trampoline still required it.

Restored the peer-authored complete capture path: current captures reject held files and unresolved holes; validation refuses last-proven substitution; tree freshness is verified before publication; only actual complete captures receive the exact witness. Adoption preserves the authored current-command behavior: a fresh exact tree, or an exact capture begun during the command, can serve the command even if the live tree subsequently changes. An old drifted capture and incomplete receipts remain refused. The existing bounded drift session is forwarded. No existing receipt was altered.

The full verified-capture suite passed 14 tests and 62 assertions, including the original post-capture drift test and the new neutral complete/held/hole corpus with a SQLite oracle. The separate neutral receipt corpus passed 28 assertions against Ajv and SQLite. No installer was launched.
