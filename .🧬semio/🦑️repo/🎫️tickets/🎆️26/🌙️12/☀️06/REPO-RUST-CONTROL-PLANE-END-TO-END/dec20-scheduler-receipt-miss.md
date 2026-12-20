# Scheduler local receipt miss progress

The repository scheduler preparation now emits one `[scheduler-receipt-miss]` progress row for a failed local receipt lookup before the usual fleet or local build decision. The versioned schema admits only a reason. The reason is the first failing existing check.

| Reason | Existing failed check |
| --- | --- |
| `receipt-missing` | Receipt open returned `ENOENT` |
| `receipt-unreadable` | Other read failure, byte limit, invalid JSON or invalid receipt |
| `compiler-environment-identity` | The combined scheduler identity mismatched |
| `source-unreadable` | Scheduler inputs or the source proof digest could not be read |
| `source-location` | An ordered scheduler input path mismatched |
| `source-identity` | Input count or ordered content digest mismatched |
| `executable-stamp` | The receipt's executable was missing or its physical stamp mismatched |
| `executable-self-proof` | The executable failed its existing source proof |

The receipt reader reports the exact observed failure without publishing environment values, field names, digests, executable or source paths, or exception messages. It preserves the pre-existing source proof re-read and runs no extra lookup or scan. A miss at the selected key supplies no information about other cache entries. The combined identity still cannot distinguish toolchain changes from a specific environment entry. Source-location observations refer to the normal local reader's manifest; they do not establish that the previously cached cut's bytes are interchangeable with the selected release cut.

- [Scheduler receipt owner](/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🔖️scheduler/🟦️.ts)
- [Admission reader and diagnostic sink](/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🟦️.ts)
- [Repository scheduler preparation](/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🧰️native-helpers/🟦️.ts)
- [Neutral fixture verification](/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🔖️scheduler/🧪️tests/miss.test.ts)

Two new tests passed, including thirteen neutral vectors checked by SQLite and a progress-port check. Eleven existing identity, receipt, source-proof and lane tests passed, with two other cases filtered. Scoped `git diff --check` passed. No Cargo, managed scheduler launch, or release installation was performed.
