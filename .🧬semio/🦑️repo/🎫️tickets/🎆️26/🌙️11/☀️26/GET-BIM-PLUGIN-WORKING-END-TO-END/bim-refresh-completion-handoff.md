# Disabled original refresh completion handoff

The isolated overlay `🗑️generated/bim-refresh-completion-handoff-stage/review.json` has SHA-256 `d015d1720f223760ad03a02b0006808469631d2e2416747929f3612bf318099e`. It layers on the private registry identity and frozen 1625 owner-key stages.

The surface refresh now offers a one-shot, opaque receipt only after funded proof of full global installation and return of the exact source. A non-reused owner serial ties the receipt to that refresh; validation requires the still-owned strong source, exact registry token and unchanged version, and an active source context. The manifest command owner retains the receipt alongside the captured NativeCloseKey, checks the current live key and cell, and revalidates the receipt under the instance borrow before returning it as ready. It discards the receipt under funding before closing the refresh and its retained source. An empty, partial or unfunded completion yields no receipt.

Both source and owner gates remain hard false, and no actor/event wire or public witness issuer is enabled. The opaque type must cross crate boundaries but has private fields and can be created only by the refresh. It is not self-validating: any future consumer must revalidate it against the originating live refresh and key. Native compilation, real cancellation and retirement tests, whole-registry mutation/version coverage and lifetime scheduling remain outstanding. A copied NativeCloseKey is not an owned lifecycle lease.

Tree-sitter checks and SQLite vectors exercise the staged source and abstract identity cases, not the native scheduler. Native execution has not been run.
