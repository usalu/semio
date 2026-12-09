# 🩹 First Errors of `semio-plugin-tests-08-2` (tests)

Workspace `Cargo.toml`, revision `rollback-CM4b-20261206T173852-1a1b8a-20261206T173852-d0c66e`, checked on g1-m06 at 2026-12-07T19:22:12Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-plugin-tests-16 -p semio-plugin-tests-15 -p semio-plugin-tests-05-5 -p semio-plugin-tests-05-4 -p semio-plugin-tests-13 -p semio-plugin-test-support -p semio-plugin-tests-02-2 -p semio-plugin-tests-06-2 -p semio-plugin-tests-14-2 -p semio-plugin-tests-04-2 -p semio-plugin-tests-08-2 -p semio-plugin-tests-09-2 -p semio-plugin-tests-01-2 -p semio-plugin-tests-mounted-grant -p semio-plugin-tests-12-2 -p semio-plugin-tests-07-2 -p semio-plugin-tests-03-2 -p semio-plugin-tests-09 -p semio-plugin-tests-20 -p semio-plugin-tests-07-3 -p semio-plugin-tests-05-3 -p semio-plugin-child -p semio-plugin-instance-ladders -p semio-plugin-window-kits`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🪙️tests-08-2/../../🪝️mounts/⚛️wp4-reactor/🧪️test-hosts/⚙️runtime-ops/../../../../🧪️tests/🔬️plugin-runtime-dff-public-action-admission/🦀️.rs:93)

```text
error[E0425]: cannot find value `MAX_PUBLIC_ACTION_STRING_BYTES` in this scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🪙️tests-08-2/../../🪝️mounts/⚛️wp4-reactor/🧪️test-hosts/⚙️runtime-ops/../../../../🧪️tests/🔬️plugin-runtime-dff-public-action-admission/🦀️.rs:93:131
   |
93 | ...{{"valueJson":"{}"}}}}"#, "x".repeat(MAX_PUBLIC_ACTION_STRING_BYTES + 1));
   |                                         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ not found in this scope
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🪙️tests-08-2/../../🪝️mounts/⚛️wp4-reactor/🧪️test-hosts/⚙️runtime-ops/../../../../🧪️tests/🔬️plugin-runtime-dff-public-action-admission/🦀️.rs:94)

```text
error[E0425]: cannot find value `MAX_PUBLIC_ACTION_STRING_BYTES` in this scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🪙️tests-08-2/../../🪝️mounts/⚛️wp4-reactor/🧪️test-hosts/⚙️runtime-ops/../../../../🧪️tests/🔬️plugin-runtime-dff-public-action-admission/🦀️.rs:94:133
   |
94 | ...{{"valueJson":"{}"}}}}"#, "x".repeat(MAX_PUBLIC_ACTION_STRING_BYTES + 1));
   |                                         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ not found in this scope
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🪙️tests-08-2/../../🪝️mounts/⚛️wp4-reactor/🧪️test-hosts/⚙️runtime-ops/../../../../🧪️tests/🔬️plugin-runtime-dff-public-action-admission/🦀️.rs:106)

```text
error[E0425]: cannot find value `MAX_PUBLIC_ACTION_BODY_BYTES` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🪙️tests-08-2/../../🪝️mounts/⚛️wp4-reactor/🧪️test-hosts/⚙️runtime-ops/../../../../🧪️tests/🔬️plugin-runtime-dff-public-action-admission/🦀️.rs:106:31
    |
106 |         assert!(body.len() <= MAX_PUBLIC_ACTION_BODY_BYTES, "scoped pack fixture must fit the public body");
    |                               ^^^^^^^^^^^^^^^^^^^^^^^^^^^^ not found in this scope
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🪙️tests-08-2/../../🪝️mounts/⚛️wp4-reactor/🧪️test-hosts/⚙️runtime-ops/../../../../🧪️tests/🔬️plugin-runtime-dff-public-action-admission/🦀️.rs:108)

```text
error[E0425]: cannot find value `MAX_PUBLIC_ACTION_BODY_BYTES` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🪙️tests-08-2/../../🪝️mounts/⚛️wp4-reactor/🧪️test-hosts/⚙️runtime-ops/../../../../🧪️tests/🔬️plugin-runtime-dff-public-action-admission/🦀️.rs:108:214
    |
108 | ...ge":0,"pageCount":1}}}}"#, "x".repeat(MAX_PUBLIC_ACTION_BODY_BYTES));
    |                                          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^ not found in this scope
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🪙️tests-08-2/../../🪝️mounts/⚛️wp4-reactor/🧪️test-hosts/⚙️runtime-ops/../../../../🧪️tests/🔬️plugin-runtime-dff-public-action-admission/🦀️.rs:109)

```text
error[E0425]: cannot find value `MAX_PUBLIC_ACTION_BODY_BYTES` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🪙️tests-08-2/../../🪝️mounts/⚛️wp4-reactor/🧪️test-hosts/⚙️runtime-ops/../../../../🧪️tests/🔬️plugin-runtime-dff-public-action-admission/🦀️.rs:109:30
    |
109 |         assert!(over.len() > MAX_PUBLIC_ACTION_BODY_BYTES);
    |                              ^^^^^^^^^^^^^^^^^^^^^^^^^^^^ not found in this scope
```

## Error 6 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🪙️tests-08-2/../../🪝️mounts/⚛️wp4-reactor/🧪️test-hosts/⚙️runtime-ops/../../../../🧪️tests/🔬️plugin-runtime-dff-public-action-admission/🦀️.rs:131)

```text
error[E0425]: cannot find value `MAX_PUBLIC_ACTION_STRING_BYTES` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🪙️tests-08-2/../../🪝️mounts/⚛️wp4-reactor/🧪️test-hosts/⚙️runtime-ops/../../../../🧪️tests/🔬️plugin-runtime-dff-public-action-admission/🦀️.rs:131:136
    |
131 | ...{{"valueJson":"{}"}}}}"#, "x".repeat(MAX_PUBLIC_ACTION_STRING_BYTES+1));
    |                                         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ not found in this scope
```

## Error 7 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🪙️tests-08-2/../../🪝️mounts/⚛️wp4-reactor/🧪️test-hosts/🖼️reactor-surfaces/🧱️unit-1/../../../../../⚛️reactor/📸️checkpoint/🧪️tests/🔬️unit/🦀️.rs:20)

```text
error[E0425]: cannot find function `admit_restored_actor` in module `super`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🪙️tests-08-2/../../🪝️mounts/⚛️wp4-reactor/🧪️test-hosts/🖼️reactor-surfaces/🧱️unit-1/../../../../../⚛️reactor/📸️checkpoint/🧪️tests/🔬️unit/🦀️.rs:20:165
   |
20 | ..._pointer);let(result,heap)=observe(||super::admit_restored_actor(&mut source,&mut original));let progress=original.progress();ass...
   |                                                ^^^^^^^^^^^^^^^^^^^^ not found in `super`
```

## Error 8 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🪙️tests-08-2/../../🪝️mounts/⚛️wp4-reactor/🧪️test-hosts/🖼️reactor-surfaces/🧱️unit-1/../../../../../⚛️reactor/📸️checkpoint/🧪️tests/🔬️unit/🦀️.rs:25)

```text
error[E0425]: cannot find function `admit_restored_actor` in module `super`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🪙️tests-08-2/../../🪝️mounts/⚛️wp4-reactor/🧪️test-hosts/🖼️reactor-surfaces/🧱️unit-1/../../../../../⚛️reactor/📸️checkpoint/🧪️tests/🔬️unit/🦀️.rs:25:573
   |
25 | ...se_grant);let(result,heap)=observe(||super::admit_restored_actor(&mut source,&mut original));assert_eq!(result.unwrap_err().kind,...
   |                                                ^^^^^^^^^^^^^^^^^^^^ not found in `super`
```
