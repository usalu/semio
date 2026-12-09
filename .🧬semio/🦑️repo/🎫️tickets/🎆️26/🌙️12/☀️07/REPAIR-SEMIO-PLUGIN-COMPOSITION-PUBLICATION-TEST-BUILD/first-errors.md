# 🩹 First Errors of `semio-plugin-composition-publication` (tests)

Workspace `Cargo.toml`, revision `rollback-CM4b-20261206T173852-1a1b8a-20261206T173852-d0c66e`, checked on g1-m06 at 2026-12-07T18:54:36Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-plugin-abi -p semio-plugin-typing-edit -p semio-plugin-tool-machine -p semio-plugin-scrub-host -p semio-plugin-interpreter-runtime -p semio-plugin-interpreter-instance -p semio-plugin-interpreter -p semio-plugin-interpreter-imports -p semio-plugin-interpreter-fixtures -p semio-plugin-interpreter-core-laws -p semio-plugin-composition-emission -p semio-plugin-composition-publication -p semio-plugin-publication-mounted -p semio-plugin-publication-mounted-tests -p semio-plugin-extension -p semio-plugin-declared-verdict -p semio-plugin-testing-caller -p semio-plugin-testing-laws -p semio-plugin-testing-instance-laws -p semio-plugin-testing-fixtures-publication -p semio-plugin-testing-fixtures -p semio-plugin-child-group-source-retention-laws -p semio-plugin-child-group-authored-laws -p semio-plugin-child-group-wire-laws`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧩️composition/📬️publication/../../🧪️tests/🧩️private-child-metadata/🦀️.rs:39)

```text
error[E0308]: mismatched types
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧩️composition/📬️publication/../../🧪️tests/🧩️private-child-metadata/🦀️.rs:39:301
   |
39 | ...ut.advance(&parent.artifact_id, &parent.dialect, None, "actor:private-genesis", None, None, DECLARATIONS, semio_framework_job::OperationId(7311), semio_framework_job::Generation(3), 1_000_000, 1, paused).u...
   |       ------- arguments to this method are incorrect                                                                                                                                                   ^^^^^^ expected `&mut RetainedAllocationEffect<'_>`, found `RetainedCloneGrant`
   |
note: method defined here
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧩️composition/📬️publication/🤝️group/🪆️child/🦀️.rs:65:12
   |
65 | ...fn advance(&mut self, parent_id: &str, parent_dialect: &ArtifactDialect, existing: Option<&ArtifactRef>, actor: &str, transaction: Option<&protocol::TransactionRef>, group_id: Option<&str>, declarations: &'static [store::MemberOpenDeclaration], operation: OperationId, generation: Generation, expires_at_us: u64, now_us: u64, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -...
   |       ^^^^^^^                                                                                                                                                                                                                                                                                                                            ----------------------------------------------------------------
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧩️composition/📬️publication/../../🧪️tests/🧩️private-child-metadata/🦀️.rs:44)

```text
error[E0308]: mismatched types
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧩️composition/📬️publication/../../🧪️tests/🧩️private-child-metadata/🦀️.rs:44:305
   |
44 | ...ut.advance(&parent.artifact_id, &parent.dialect, None, "actor:private-genesis", None, None, DECLARATIONS, semio_framework_job::OperationId(7311), semio_framework_job::Generation(3), 1_000_000, 1, denied).u...
   |       ------- arguments to this method are incorrect                                                                                                                                                   ^^^^^^ expected `&mut RetainedAllocationEffect<'_>`, found `RetainedCloneGrant`
   |
note: method defined here
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧩️composition/📬️publication/🤝️group/🪆️child/🦀️.rs:65:12
   |
65 | ...fn advance(&mut self, parent_id: &str, parent_dialect: &ArtifactDialect, existing: Option<&ArtifactRef>, actor: &str, transaction: Option<&protocol::TransactionRef>, group_id: Option<&str>, declarations: &'static [store::MemberOpenDeclaration], operation: OperationId, generation: Generation, expires_at_us: u64, now_us: u64, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -...
   |       ^^^^^^^                                                                                                                                                                                                                                                                                                                            ----------------------------------------------------------------
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧩️composition/📬️publication/../../🧪️tests/🧩️private-child-metadata/🦀️.rs:48)

```text
error[E0308]: mismatched types
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧩️composition/📬️publication/../../🧪️tests/🧩️private-child-metadata/🦀️.rs:48:301
   |
48 | ...ut.advance(&parent.artifact_id, &parent.dialect, None, "actor:private-genesis", None, None, DECLARATIONS, semio_framework_job::OperationId(7311), semio_framework_job::Generation(3), 1_000_000, 1, grant).u...
   |       ------- arguments to this method are incorrect                                                                                                                                                   ^^^^^ expected `&mut RetainedAllocationEffect<'_>`, found `RetainedCloneGrant`
   |
note: method defined here
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧩️composition/📬️publication/🤝️group/🪆️child/🦀️.rs:65:12
   |
65 | ...fn advance(&mut self, parent_id: &str, parent_dialect: &ArtifactDialect, existing: Option<&ArtifactRef>, actor: &str, transaction: Option<&protocol::TransactionRef>, group_id: Option<&str>, declarations: &'static [store::MemberOpenDeclaration], operation: OperationId, generation: Generation, expires_at_us: u64, now_us: u64, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -...
   |       ^^^^^^^                                                                                                                                                                                                                                                                                                                            ----------------------------------------------------------------
```
