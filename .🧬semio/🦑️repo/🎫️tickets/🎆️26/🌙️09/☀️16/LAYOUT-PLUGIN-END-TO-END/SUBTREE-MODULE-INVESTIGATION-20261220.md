# Missing Test-File Subtree Module

The native test-file command mounts `⌨️command/🌲️subtree/🦀️.rs`, but the directory is absent. Its sole call requires selection against workspace observation, admitted suite tables, cancellation and directory boundary and width refusals. The policy limits selected files to 256.

The replica restore dry run found no recorded deletion for this path. A search of the Repo source and retained local .cache/f trees found no matching module. The mounted command also has no subtree-specific unit tests in its existing test module. A faithful implementation requires a bounded workspace traversal with suite ownership, helper and fixture exclusions, and cancellation behavior. No substitute was written during this investigation.

The recent Repo control-plane ticket identifies subtree selection as work under design, and the native command contains a new mount without its implementation. `repo claim who` reported no active claim on the command file, with 1,066 pending stale claim records, so that result does not establish an absence of concurrent work.

A new bounded selector now mounts at the previously missing path. It rejects symlinked entries and external or oversized paths, skips generated and fixture folders, observes registered suite ownership and helpers, sorts selected names, and refuses after 256 selections or 65,536 visited entries. Seven neutral filename cases agree with the installed picomatch library. The focused Rust test is queued, so actual compiler and live-directory behavior remain unverified.

Added a nested physical workspace integration fixture with a registered file and declared helper. The Rust law checks actual selection against its neutral expected path. The managed Rust test timed out after 300 seconds without a verdict.
