# 🩹 First Errors of `semio-framework-job-native-encoding` (tests)

Workspace `🧰️framework/Cargo.toml`, revision `tree-20261222T0000`, checked on g1-m02 at 2026-12-22T06:06:58Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path 🧰️framework/Cargo.toml --jobs 4 -p semio-framework-math-sampling-decoding -p semio-framework-math-sampling-vocabulary -p semio-framework-math-sampling-engine -p semio-framework-math-sampling-constraints -p semio-framework-math-sampling-testing -p semio-framework-math-sampling-workspace -p semio-framework-math-rank -p semio-framework-math-dense -p semio-framework-job-park -p semio-framework-job-context-ledger -p semio-framework-job-context -p semio-framework-job-capture -p semio-framework-job-native-encoding -p semio-framework-job-native-decode -p semio-framework-job-testing-caller -p semio-framework-job-context-step -p semio-framework-job-failure -p semio-framework-job-headless -p semio-framework-job-work-grant -p semio-framework-job-scope -p semio-framework-job-worker-authority -p semio-framework-job-worker -p semio-framework-job-owned-text -p semio-framework-job-progress`

## Error 1 (🔨️modules/🧵️job/⏱️context/🛫️encoding/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:169)

```text
error[E0614]: type `std::option::Option<_>` cannot be dereferenced
   --> 🔨️modules/🧵️job/⏱️context/🛫️encoding/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:169:200
    |
169 | ...>::new();bytes.try_reserve_exact(count).unwrap();*output=Some(bytes);*physical=RetainedCloneProgress{copied_items:1,retained_cap...
    |                                                     ^^^^^^^ can't be dereferenced
```

## Error 2 (🔨️modules/🧵️job/⏱️context/🛫️encoding/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:175)

```text
error[E0614]: type `std::option::Option<_>` cannot be dereferenced
   --> 🔨️modules/🧵️job/⏱️context/🛫️encoding/📦️packages/🦀️rust/../../🧪️tests/🦀️.rs:175:203
    |
175 | ...:new();bytes.try_reserve_exact(charged).unwrap();*output=Some(bytes);*physical=RetainedCloneProgress{copied_items:1,retained_cap...
    |                                                     ^^^^^^^ can't be dereferenced
```
