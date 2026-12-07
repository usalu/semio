# Release preparation and root help

The combined managed Cargo check compiled the capacity request and admission crates together in 4 minutes 51 seconds. The resulting macOS build is using source 833204e5dd70. Its full source index and all 29 selected physical input hashes were verified before submitting Linux ARM64 and Windows AMD64 builds of that same source.

## Release lock scope

While capturing the release, the old producer attempted to reconcile lockfiles from plugins including writer and flow. Some unrelated workspaces lacked packages in the offline registry. The release producer now passes the compiler's actual manifest to the existing staged workspace resolver. It settles the owning workspace lock. When it cannot establish ownership it falls back to the full lock roster. The change applies to later captures.

Two independently verified physical source rosters and Cargo's own locate-project command selected the root manifest. Source 833204e5dd70 contains 175,347 captured files and 191 eligible lock roots. The CLI consumes one. A neutral fixture also tests the fallback for an unresolved manifest. The full release suite exposed a missing scratch parent on a fresh state directory, which has been repaired, and an obsolete synthetic native binary, which is being corrected. [Physical workspace comparison](🗑️generated/routes/833204e5dd70-release-lock-roster.json)

## Rust root help

The Rust build-time catalogue now renders the native command table and sorted command names once for each language. Previously every root help invocation decoded the launcher and command catalogues and formatted the table. Every unknown root command collected, sorted and joined its choices. The public root tree and locale remain the authorities.

In each language the independent catalogue and SQLite oracle verified all 40 native help rows and 75 unique command names. The native appendix matched the bytes returned by the previous optimized macOS executable. The prior release predates test-rust, so the complete old error-choice list has one fewer command. The new help sources match the corrected release checkout. A whole-executable latency comparison awaits the release link. [Generator proof](🗑️generated/routes/root-appendix-public-parity.log)

## Corrected composition and release gates

The first macOS source gate for 833204e5dd70 refused the new help generator at 268,974 bytes against its 262,144-byte allowance. I corrected the ownership split. The CLI build script supplies its own launcher registry and native command tree to the help generator. The generator's public Rust interface takes strings, and its output matched the independent bilingual check. The actual application build script produced all 11 generated products. The strict precompiler gate then passed 406 macOS, 406 Linux and 405 Windows MSVC units, including the generated inputs. The help generator occupies 246,909 bytes on all three. The next registered macOS release has entered the capacity queue.

All seven frozen-publication tests now pass. The suite uses real linked Mach-O, ELF and PE fixtures independently verified by LLVM. [Publication and fixture proof](release-native-fixtures-and-collector-diagnostics.md) · [Help source roster](🗑️generated/routes/native-root-build-roster.json) · [Parity after ownership repair](🗑️generated/routes/root-appendix-boundary-parity.log)

## Measured public capture

The next registered release captured 175,368 files and 1,723 MiB in 73 seconds over two observations. The previous registered release captured 175,347 files and the same reported volume in 402 seconds over three observations. It logged 100 staged lockfile refreshes and 86 unrelated offline failures. The corrected run logged zero of either. The elapsed difference includes concurrent machine load and one fewer observation. The 1cb072f22012 checkout's full digest, lock and selected physical source files were independently verified. The Windows build was moved to this successor to free capacity for the macOS producer. The earlier Linux compiler remains a separate source qualification. [Old capture](🗑️generated/routes/capacity-pair-corrected-release.log) · [New capture](🗑️generated/routes/help-composition-corrected-release.log)

## Linux compiler finding

The Linux release compiler reached the full CLI and failed at the direct import of the Print Tectonic custody crate. The method calls were present, but the CLI manifest lacked the direct Cargo dependency. I restored the single dependency and its lock entry. All four locked graphs now bind that Rust extern to the owning crate, including both Windows toolchains. The ARM64 Rust compiler then type-checked the complete CLI library and the Print owner using the actual release dependency artifacts and current generated products. This check emits metadata. The next frozen build must still link and run.

The corrected prerelease gates passed 407 macOS, 407 Linux and 406 Windows MSVC units. Compilation of the prior Windows source was cancelled because it contained the same unresolved import. The next macOS source producer is registered. [Four target graphs](🗑️generated/routes/print-custody-cli-binding.json) · [Full Rust type-check](🗑️generated/routes/print-custody-cli-real-linux.log)
