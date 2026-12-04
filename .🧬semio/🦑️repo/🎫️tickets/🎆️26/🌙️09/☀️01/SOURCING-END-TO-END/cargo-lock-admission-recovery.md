# Cargo lock admission and CLI recovery

At 12:09 CET the live repo CLI could not start certain operations. The tool runner imported `cargoFrozenLockCommandV1` while the shared Cargo grant module exposed only the new subcommand parser. The existing command-capacity test reproduced the missing export before assertions. Further live imports of `cargoLockCommandV1` arrived while the tool runner edit was in progress.

The Cargo grant schema now declares its lockfile-resolution subcommands and the explicit frozen flag combinations. The Cargo grant module exports both classifiers. The generic classifier recognizes `update` and `generate-lockfile`. The frozen classifier requires one of those commands and either `--frozen` or both `--locked` and `--offline`. It ignores operands after `--` and distinguishes recognized option values from flags. The already-edited tool runner limits lightweight classification to the default Cargo operation and retains the explicit heavy override.

Managed `repo tools exec` recovered. The focused command-capacity case passed 133 assertions against its existing JSON and SQLite conformance fixtures. The full tool-run suite and the repository Cargo lock-only suite passed 21 tests and 225 assertions together. The latter uses a Python oracle. `git diff --check` passed on the two edited files. The active Sourcing and native Hub build owners kept their original PIDs through the outage.

Production changes were limited to the grant implementation and schema under `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🦀️cargo-grant`. Other agents' caller and conformance edits were preserved.
