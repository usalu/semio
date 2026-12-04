# Rust source scopes and retained autofix revisions

Rust and Go now classify a Rust path as a file, including an uppercase extension. A file audit includes the file, its sections and its definitions. A folder path with or without a trailing slash selects the same descendants. The case without a slash previously returned zero of two expected files in the neutral codebase fixture. The Rust filesystem context and codebase suites passed all 34 tests.

The native audit reads one cache document at a time, keeps matching findings in physical document order and checks cancellation between documents. The public CLI selected three findings against an independent SQLite query. The native autofix command now uses the same physical workspace and revision-checked publication as the human file editor. It preflights its inputs, reports conflicts, and retains the exchanged predecessor in the checkout’s workspace journal. The editor’s portable path, UTF-8 and 1 MiB source limits apply. A later per-file refusal can leave previously published files fixed and recoverable.

An isolated public process repaired the existing language-neutral TypeScript fixture byte-for-byte, created the retention journal, and returned the same content on the second invocation. No shared source file was passed to autofix. The public fixture lives in [verify-source-scope.py](verify-source-scope.py).
