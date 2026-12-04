# Cargo Membership Regression

The framework ownership test now checks each explicitly declared root workspace member physically under framework. It verifies the package declares the root workspace and that a framework exclusion matches the package or an ancestor. Both TOML parsers must agree. The current topology has 686 such members, including the two compiler syntax packages.

The focused test passed with `repo tools exec --light bun -- test ./🧰️framework/🧪️tests/🧱️ownership/🟦️.ts --test-name-pattern 'the General workspace excludes ancestor-owned packages under its root'` (1 passed). An independent Node check using `@iarna/toml` confirmed all 686 have exact exclusions and root ownership. The full file run had 3 passes and one pre-existing failure in the General native workspace closure test for `🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🎟️context/🌉️call/📥️input/📡️wire/📦️packages/🦀️rust`.

The existing Cargo nested ownership fixture exercises foreign packages and Cargo metadata separately. No Cargo workspace manifest or lockfile was changed for this regression, and no Cargo build or fetch was launched.

## Closure Assertion Investigation

The focused regression passed again after formatting. The existing closure assertion's fixture requires every framework workspace member under `🛍️products/` to have a `semio-framework-` name and a `framework` or `test` role. Nine current member manifests violate that name requirement. The first is `semio-plugin-actor-input-wire`, whose manifest declares framework ownership and role; `semio-plugin-host-wake-policy` also declares the `product` role. Its package is used by three sibling wake packages. These explicit package declarations and dependency edges conflict with the fixture policy; the evidence does not establish whether to rename packages, move workspace ownership, change roles, or revise the fixture. No closure policy, package manifest, or dependency was changed.
