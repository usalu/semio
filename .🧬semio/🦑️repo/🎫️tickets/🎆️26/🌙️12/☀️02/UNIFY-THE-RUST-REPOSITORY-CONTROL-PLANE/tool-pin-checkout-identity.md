# Tool pin inventories hold one physical checkout

A single inventory formerly canonicalized the workspace pathname independently for each new pin document. In the regression fixture it read the first value from the original checkout and the second value from the replacement. This produced versions 1 and 4 even though no checkout contained that pair.

The Rust registry now keeps a physical directory handle for the inventory lifetime. Each distinct file is observed relative to that handle, bounded, checked for mid-read change and then cached. A later inventory opens the new checkout and sees its values. Internal symlinks can resolve to another member of the selected checkout while that checkout remains at its original path. External aliases are refused. The Windows handle permits the publisher to rename its directory between reads. Each individual Windows read pins and verifies the current physical directory before walking through it. The ordinary version-only query still has a 64 KiB bound, and the inventory bound remains 16 MiB per document.

## Verification

The red Rust regression returned 4 instead of 2 on macOS after replacing the physical directory between reads. The revised registry passed all eight tests on macOS. A Python reference independently followed a POSIX directory descriptor across the same two renames, decoding the shared neutral fixture through SQLite. An ARM64 Linux 6.18.60 guest ran the final regression, including inside and outside symlinks, with an independently opened second inventory. The executable digest was `f7143770b1799ec2149a423c6a2b1f2cf9bf14584eb1abfc474f44bc129deace`. The source hashes in the receipt matched the worktree after execution.

The tool registry's new dependency is an existing first-party Rust filesystem crate, enabled only for the pin and resolver features. The macOS, Linux and Windows locked graph audits still contain 460, 460 and 456 build units respectively. A Windows fleet invocation returned `no ready checkout candidate for win32-x64` at 03:09 CET. Native Windows behavior remains unverified.

## Public CLI and Windows linkage

The final macOS CLI SHA-256 was `325b51918101452d03b0f567532fdce2f4944dcdf80fdf3ce1009cb8d123dffe`. All 36 live registry entries and their complete pin objects matched the previous CLI in English and German, including all 23 entries with a resolved version. Both CLIs produced identical inventory bytes across 70 calls in five staged installation layouts. The new CLI passed six localized registry calls, four primary/alias execution checks and all eight Cargo TOML cases against Python tomllib. The same immutable executable was handed to the graph and Go verification owners.

The final Rust test program cross-linked for Windows AMD64 using the installed GNU-LLVM target. Its PE machine field was 0x8664 and its SHA-256 was `4d79777726c5042d9dc48ed309243dc21efc9dc26c71c57cfcb87588e80dc40b`. The MSVC Rust standard library was unavailable locally. The final macOS package runs passed all eight registry cases and the complete physical workspace suite.
