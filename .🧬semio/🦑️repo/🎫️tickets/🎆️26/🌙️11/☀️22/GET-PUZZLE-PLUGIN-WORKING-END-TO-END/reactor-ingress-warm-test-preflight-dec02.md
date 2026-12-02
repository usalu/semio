# Reactor ingress native test preflight

The regression is `command_ingress_turn::liveness_tests::empty_ingress_eventually_lends_under_a_small_same_source_grant`, compiled in the `semio-plugin-reactor-turn` own unit-test target at `⚛️reactor/🔄️turn/📦️packages/🦀️rust/Cargo.toml`. It is behind `cfg(test)`, needs no feature on that owner, and its manifest dev dependencies request `semio-framework-job/testkit`, `semio-os-kernel/mutation-testing`, and `semio-framework-async/entrypoint`.

The `🗑️generated/n2` native lane has reactor-turn library fingerprint `473bfcdd202e5fbc` and only its rmeta, no reactor-turn test executable. The required job testkit `83907d013c366ada`, kernel mutation-testing `8a94c76ea2c2acc1`, and async entrypoint/testkit `da17533f9bda86ba` variants are likewise rmeta only. The test must compile linked dev dependencies; the existing metadata cannot be substituted for executable link artifacts. The owner of the regression independently confirmed reactor core and runtime ops are also rmeta only, and no ready native relinker was identified. Thus a test filter is narrow in execution but does not imply a small compilation closure.

From the repository root, after checking inode and capacity headroom, the targeted managed invocation is:

```sh
CARGO_TARGET_DIR="<absolute-ticket>/🗑️generated/n2/t" CARGO_BUILD_BUILD_DIR="<absolute-ticket>/🗑️generated/n2/b" repo tools exec cargo -- test --offline --locked --manifest-path 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔄️turn/📦️packages/🦀️rust/Cargo.toml --lib empty_ingress_eventually_lends_under_a_small_same_source_grant -- --nocapture --test-threads=1
```

Replace `<absolute-ticket>` with the active ticket path. The substring filter selects the named test without assuming the enclosing module prefix; confirm Cargo reports exactly one test. This is a proposed invocation, not an observed successful run. Appropriate pinned toolchain and environment must match the lane to maximize reuse; changed source, features and test profile may trigger compilation.

The first read-only check saw zero free filesystem inodes, while a later check saw 39,465 after concurrent host reclamation; free space changes quickly. At inspection `/proc/meminfo` showed about 10.2 GiB available memory and 2.2 GiB free swap, not a reservation or guarantee of host warden admission. No compiler or test was launched by this audit.
