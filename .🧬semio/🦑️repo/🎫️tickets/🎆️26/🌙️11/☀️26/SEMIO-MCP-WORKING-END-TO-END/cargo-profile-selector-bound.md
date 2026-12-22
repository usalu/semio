# Cargo profile selector bound

The authored profile policy permits 512 selectors, but the process ingress schema had retained an older 256 cap and 1,024 total argument cap. Real Note component consumption emitted 258 valid selectors and failed at ingress. The ingress schema now matches the canonical 512 maximum and its 512 declared arguments plus two arguments per selector, giving a 1,536 total argument limit. The existing per-argument, serialized-byte, uniqueness and mode validation remain unchanged.

The existing consistency test failed before the change (256 versus 512). Afterward the exact process test passed 6 tests / 38 assertions. A language-neutral count fixture exercises 0, 256, 257, 258, 512 and rejected 513 selectors against independent Ajv and SQLite checks. The user’s managed retry was started separately.

The actual 258-selector Note profile, with representative near-256-character Windows manifest and config paths, encoded to 21,597 UTF-16 code units including the terminating NUL under Python `subprocess.list2cmdline`, below the Windows 32,767-unit process limit. This is not a universal bound: a schema-valid 512-long-name example measured 61,446 units, so large future selectors still need an owned compact transport for Windows. Python standard-library `tomllib` confirmed the actual 258 newline-joined assignments parse to the same TOML values as each individual assignment (18,189 bytes). Existing ingress captures a digest-addressed JSON effective-config observation after `cargo config get`; it does not provide an owned Cargo TOML selector file. A safe file transport would need coordinated physical custody, config-get and compiler spawn, precedence and receipt/provenance validation. No such change was made while the managed retry was active.

Changed paths:

- `🧰️framework/🔨️modules/🏃️process/🏗️build/🎚️mode/⚙️cargo/🧬️schema/🔣️.json`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🎚️mode/⚙️cargo/🧪️tests/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🎚️mode/⚙️cargo/🧪️tests/selector-count.json`

Temporary output: `🗑️generated/cargo-profile-selector-sample.json`.
