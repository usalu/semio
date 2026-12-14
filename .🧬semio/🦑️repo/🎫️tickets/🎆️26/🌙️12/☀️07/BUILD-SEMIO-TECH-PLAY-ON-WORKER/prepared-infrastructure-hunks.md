# Prepared Infrastructure Hunks

Prepared only; no source applied. Archive SHA-256 `6f5fbd6b1b9c1eefc5034f1f152a30cd990a265088b5fcb24205da1a6f36e018`; all archive members checked against `source-cut.json`. Current-base hashes below are observations, not locks: after rebaseline and before every edit reread the target, revalidate the hash and hunk context, and reconcile any peer changes instead of blindly applying. No common merge ancestor is claimed.

Apply group order only after rebaseline is complete: scoped GC; graph and dependency recovery; TOML; explicit promotion. The explicit-promotion regression was not in the archive and must be designed/run before that group is used. Already-matching files are recorded as prerequisites, not emitted as patches.

## 01-scoped-gc

- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/⌨️command/🟦️.ts`: base `5e7b650b24e7e9ebb4fc47e76c7dc637911aceafab99448ec1ec3cc7fcd3bb77`; archived target `2844c6db27967acb49d3c6d4516b03284a844b13fe1ab872292ab3a84da216fd`; 4 changed blocks
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/🧪️tests/🟦️.ts`: base `c263d7ae1cede7a396df48d21c0d2459eb3728d952ae581cc3c3e47708dcaa05`; archived target `46cbae492d973dcccb142dbacccc56dc274992dde3b9b04eb68c3c08c9b145c7`; 2 changed blocks

Patch `prepared-01-scoped-gc.patch` SHA-256 `6d624f2f06d9031687e92f53b488dff3107867ce970dcd92e9fc2ef302957ca9` (7349 bytes).

## 02-graph-dependencies

- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🚦️trampoline/🟦️.ts`: base `d0c9904d5be30caba6ea073f775c4715ac65e1ae7a484b1a3720159be55047b8`; archived target `be0910f523a4097812122758644214af41a8efe4f17984cd836ed73170298a6e`; 2 changed blocks
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚀️bootstrap/⌨️cli/🧬️schema/🔣️.json`: base `f8fa1e094c9fd277e4fb8fcea595067431a6ee4f2d17ad46288ff16dd44b36fc`; archived target `72581448b3769039316a6fac9913009d491531c4e41cf6ac19963d5aa0a0f128`; 2 changed blocks
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚀️bootstrap/⌨️cli/🟦️.ts`: base `3f199f31c0d06372ceff880b155d15ec8ab0d24b3c742f3a82824205c8776127`; archived target `49c7f9f628086261f8eaf9e33a0bb5d34649385f46fac8903b3e50732432b20a`; 5 changed blocks
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚀️bootstrap/⌨️cli/🔌️ports/🟦️.ts`: base `045c1a7481f1c45b1f547ba65c7ef4ac7499611fcba7922a90f2d180d8df40da`; archived target `8a37478f44613ebeae06ae026435ca565ef911d14b7bad2628b847df8939f43b`; 1 changed blocks
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🟦️.ts`: base `d27b293d3cdd878c761cf71b4fc3b29afacf832fd627f14eefd456cda1008a6d`; archived target `67c1ca64da88a2a89c4fc1a2862a47470a62d78da8d477b8b1c1e4e7e869ac7c`; 1 changed blocks
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚀️bootstrap/⌨️cli/🧪️tests/🦀️dependency-recovery/🟦️.ts`: base `005cb3e8f276a581fe646f1521d5ce69fc81c584971bed09ee5bdc236ef179be`; archived target `57d95110a83c9b7a6f777c9c9612eaddbc3a257db7399dbdc0636c962469ee25`; 1 changed blocks
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚀️bootstrap/🌱️sources/🟦️.ts`: base `a123ff137097af015249cf1fe7c5b7ff1daf44c2c79ab71e8c514808590d780f`; archived target `a123ff137097af015249cf1fe7c5b7ff1daf44c2c79ab71e8c514808590d780f`; already matches
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚀️bootstrap/🟦️.ts`: base `c812f64c17fbb8c74bc410d2361611f6e19a7163dce6ba24c41b901fadcbd136`; archived target `249971408a546be510543f2ef9553b284d7499fded8ad425be796763c22b1137`; 2 changed blocks
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚀️bootstrap/🧪️tests/🟦️.ts`: base `4215e7d6bafbfd874000da4c1504878dae1ec85a96f7b5ee5cada5ded5ff22a5`; archived target `907a1e5f09ba19ebdabd810a02139e68fdf3c853c809375978f4f2e2d2877c45`; 1 changed blocks
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧪️tests/🕸️graph/🚀️dependency-bootstrap/🟦️.ts`: base `76e0cd272d1115f094b982c317d98bcbbe532fa9dbaa968524778567e1fcb833`; archived target `3228428c248726f13a189553e65524e516ea4a33688f2e3033a0d10f4c1de666`; 1 changed blocks
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/⌨️commands/🟦️.ts`: base `e023c647fbed063d4734837250e5d031ec64773330a3ce7473965f6ec54c13c1`; archived target `8840014301b34abd92168a3ce1464dae482892129c442411d0235f43ca14fe03`; 3 changed blocks
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/📜️script.ts`: base `8f4488b1673b6acdf52d2220a509f1529b8829c6c1f94080ce569b8d3d2e7bb3`; archived target `16ba310d4af6a08423fc7f2a9bdaa27fa211564b84059c6488c0213a678dbccc`; 2 changed blocks

Patch `prepared-02-graph-dependencies.patch` SHA-256 `3beb3dbfb15f627bbe23a3739f2784da72ac87a4a61b068c73a11773cfcb0097` (38799 bytes).

## 03-toml

- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🧪️test/🕸️dependencies/🟨️.mjs`: base `bce43a4a7cf9a0a0652840fc8fc423d4628cc677ec56f30c5e235353c509e45b`; archived target `9b082d1684d455ee14b7911f3371a73b417d5c63c7217faac15b3b0b7ebe9921`; 3 changed blocks
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🧪️test/🕸️dependencies/🧪️tests/🟦️.test.ts`: base `de95165445d6f1a0c390187ae0904acc30ec461be59be7ea32270cd820dbfe8b`; archived target `de95165445d6f1a0c390187ae0904acc30ec461be59be7ea32270cd820dbfe8b`; already matches

Patch `prepared-03-toml.patch` SHA-256 `8a72b18ed275d6ee0fe4f0d13b73c49f189affc9de1db06776df2738e5199987` (1769 bytes).

## 04-explicit-promotion

- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/📤️promotion/🟦️.ts`: base `360ba1540ea31f9d0dbad17bab34d2e20b512557aa0a84c4c4391487bd4ecae3`; archived target `4832ce0b264f112f7eb3927fa9c10d6120f4e0e82513c1da8242bf2c0d1a64d8`; 8 changed blocks
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🔁️promoter/🟦️.ts`: base `a0780e9a0250be26be19d826e8c5b61be794541074fc308e8c62ce5a2cc8d1f9`; archived target `055963d45e47e7d35f3433fd705c0e9bf63bc9f28b916b45d642afbb4ae47e4e`; 2 changed blocks

Patch `prepared-04-explicit-promotion.patch` SHA-256 `975eb5e83359fb2234b1e636c9af9f377737ea0558b298a7203ac9d4244e24ca` (8130 bytes).

## Verification after reconciliation

- Scoped GC: focused SQLite-oracle test `explicit areas never run either global orphan sweep`; confirm unscoped full behavior and idle mode.
- Graph/dependencies: existing trampoline/partition fixtures, exact authored JS and Cargo target positive and negative cases, Original/control and cancellation tests; verify no storage/network bypass.
- TOML: scanner/esbuild regression and real Cargo metadata; test file is already identical at preparation time.
- Explicit promotion: add focused changed installed-package and unchanged-digest staging regressions; ensure manual foreground and current-command semantics stay intact.

Machine-policy reconciliation, fleet collector lease mitigation, and all non-archived fixes are intentionally not included in these patches.
