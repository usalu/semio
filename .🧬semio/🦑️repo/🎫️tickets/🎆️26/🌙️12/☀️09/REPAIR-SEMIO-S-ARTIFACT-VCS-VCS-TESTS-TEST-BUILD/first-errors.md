# 🩹 First Errors of `semio-s-artifact-vcs-vcs-tests` (tests)

Workspace `✏️s/🔌️plugins/🌿️vcs/🗿️artifacts/🌿️vcs/Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m06 at 2026-12-09T07:05:25Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path ✏️s/🔌️plugins/🌿️vcs/🗿️artifacts/🌿️vcs/Cargo.toml --jobs 1 -p semio-s-artifact-vcs-vcs-v1 -p semio-s-artifact-vcs-vcs-editor -p semio-s-artifact-vcs-vcs-editor-unit-tests -p semio-s-artifact-vcs-vcs-viewer -p semio-s-artifact-vcs-vcs-inferences -p semio-s-artifact-vcs-vcs-schema -p semio-s-artifact-vcs-vcs-tests -p semio-s-artifact-vcs-vcs-mutations -p semio-s-artifact-vcs-vcs`

## Error 1 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/././././././../../../../../⚙️operations/🧪️tests/🔬️unit/🦀️.rs:20)

```text
error[E0425]: cannot find function `assert_mutation_inverse_sum_law` in this scope
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/././././././../../../../../⚙️operations/🧪️tests/🔬️unit/🦀️.rs:20:5
   |
20 |       assert_mutation_inverse_sum_law(&mutation, &base).await;
   |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
  ::: 🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📦️packages/🦀️rust/../../🧪️tests/⚖️protocol-laws/🧮️operation-and-mutation-laws/🦀️.rs:56:1
   |
56 | / pub async fn assert_mutation_inverse_law<P, Op>(base: &P, mutation: &Op)
57 | | where
58 | |     P: Clone + PartialEq + std::fmt::Debug,
59 | |     Op: crate::Mutation<P> + crate::ColdMutation<P>,
   | |____________________________________________________- similarly named function `assert_mutation_inverse_law` defined here
   |
help: a function with a similar name exists
   |
20 -     assert_mutation_inverse_sum_law(&mutation, &base).await;
20 +     assert_mutation_inverse_law(&mutation, &base).await;
   |
help: consider importing one of these functions
   |
 1 + use crate::protocol::protocol_laws::assert_mutation_inverse_sum_law;
   |
 1 + use semio_os_kernel::protocol_laws::assert_mutation_inverse_sum_law;
   |
```

## Error 2 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/././././././../../../../../⚙️operations/🧪️tests/🔬️unit/🦀️.rs:28)

```text
error[E0425]: cannot find function `assert_mutation_inverse_sum_law` in this scope
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/././././././../../../../../⚙️operations/🧪️tests/🔬️unit/🦀️.rs:28:5
   |
28 |       assert_mutation_inverse_sum_law(&mutation, &base).await;
   |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
  ::: 🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📦️packages/🦀️rust/../../🧪️tests/⚖️protocol-laws/🧮️operation-and-mutation-laws/🦀️.rs:56:1
   |
56 | / pub async fn assert_mutation_inverse_law<P, Op>(base: &P, mutation: &Op)
57 | | where
58 | |     P: Clone + PartialEq + std::fmt::Debug,
59 | |     Op: crate::Mutation<P> + crate::ColdMutation<P>,
   | |____________________________________________________- similarly named function `assert_mutation_inverse_law` defined here
   |
help: a function with a similar name exists
   |
28 -     assert_mutation_inverse_sum_law(&mutation, &base).await;
28 +     assert_mutation_inverse_law(&mutation, &base).await;
   |
help: consider importing one of these functions
   |
 1 + use crate::protocol::protocol_laws::assert_mutation_inverse_sum_law;
   |
 1 + use semio_os_kernel::protocol_laws::assert_mutation_inverse_sum_law;
   |
```

## Error 3 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/././././././../../../../../⚙️operations/🧪️tests/🔬️unit/🦀️.rs:35)

```text
error[E0425]: cannot find function `assert_mutation_inverse_sum_law` in this scope
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/././././././../../../../../⚙️operations/🧪️tests/🔬️unit/🦀️.rs:35:5
   |
35 |       assert_mutation_inverse_sum_law(&add_tag("wip".into()), &base).await;
   |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
  ::: 🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📦️packages/🦀️rust/../../🧪️tests/⚖️protocol-laws/🧮️operation-and-mutation-laws/🦀️.rs:56:1
   |
56 | / pub async fn assert_mutation_inverse_law<P, Op>(base: &P, mutation: &Op)
57 | | where
58 | |     P: Clone + PartialEq + std::fmt::Debug,
59 | |     Op: crate::Mutation<P> + crate::ColdMutation<P>,
   | |____________________________________________________- similarly named function `assert_mutation_inverse_law` defined here
   |
help: a function with a similar name exists
   |
35 -     assert_mutation_inverse_sum_law(&add_tag("wip".into()), &base).await;
35 +     assert_mutation_inverse_law(&add_tag("wip".into()), &base).await;
   |
help: consider importing one of these functions
   |
 1 + use crate::protocol::protocol_laws::assert_mutation_inverse_sum_law;
   |
 1 + use semio_os_kernel::protocol_laws::assert_mutation_inverse_sum_law;
   |
```

## Error 4 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/././././././../../../../../⚙️operations/🧪️tests/🔬️unit/🦀️.rs:39)

```text
error[E0425]: cannot find function `assert_mutation_inverse_sum_law` in this scope
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/././././././../../../../../⚙️operations/🧪️tests/🔬️unit/🦀️.rs:39:5
   |
39 |       assert_mutation_inverse_sum_law(&remove_tag("wip".into()), &with_tag).await;
   |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
  ::: 🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📦️packages/🦀️rust/../../🧪️tests/⚖️protocol-laws/🧮️operation-and-mutation-laws/🦀️.rs:56:1
   |
56 | / pub async fn assert_mutation_inverse_law<P, Op>(base: &P, mutation: &Op)
57 | | where
58 | |     P: Clone + PartialEq + std::fmt::Debug,
59 | |     Op: crate::Mutation<P> + crate::ColdMutation<P>,
   | |____________________________________________________- similarly named function `assert_mutation_inverse_law` defined here
   |
help: a function with a similar name exists
   |
39 -     assert_mutation_inverse_sum_law(&remove_tag("wip".into()), &with_tag).await;
39 +     assert_mutation_inverse_law(&remove_tag("wip".into()), &with_tag).await;
   |
help: consider importing one of these functions
   |
 1 + use crate::protocol::protocol_laws::assert_mutation_inverse_sum_law;
   |
 1 + use semio_os_kernel::protocol_laws::assert_mutation_inverse_sum_law;
   |
```

## Error 5 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/././././././../../../../../⚙️operations/🧪️tests/🔬️unit/🦀️.rs:48)

```text
error[E0425]: cannot find function `assert_mutation_inverse_sum_law` in this scope
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/././././././../../../../../⚙️operations/🧪️tests/🔬️unit/🦀️.rs:48:9
   |
48 |           assert_mutation_inverse_sum_law(&mutation, &base).await;
   |           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
  ::: 🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📦️packages/🦀️rust/../../🧪️tests/⚖️protocol-laws/🧮️operation-and-mutation-laws/🦀️.rs:56:1
   |
56 | / pub async fn assert_mutation_inverse_law<P, Op>(base: &P, mutation: &Op)
57 | | where
58 | |     P: Clone + PartialEq + std::fmt::Debug,
59 | |     Op: crate::Mutation<P> + crate::ColdMutation<P>,
   | |____________________________________________________- similarly named function `assert_mutation_inverse_law` defined here
   |
help: a function with a similar name exists
   |
48 -         assert_mutation_inverse_sum_law(&mutation, &base).await;
48 +         assert_mutation_inverse_law(&mutation, &base).await;
   |
help: consider importing one of these functions
   |
 1 + use crate::protocol::protocol_laws::assert_mutation_inverse_sum_law;
   |
 1 + use semio_os_kernel::protocol_laws::assert_mutation_inverse_sum_law;
   |
```

## Error 6 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/././././././../../../../../⚙️operations/🧪️tests/🔬️unit/🦀️.rs:66)

```text
error[E0782]: expected a type, found a trait
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/././././././../../../../../⚙️operations/🧪️tests/🔬️unit/🦀️.rs:66:19
   |
66 |     let outcome = MutationKind::diff(&payload, &base);
   |                   ^^^^^^^^^^^^
   |
help: you can add the `dyn` keyword if you want a trait object
   |
66 |     let outcome = <dyn MutationKind>::diff(&payload, &base);
   |                   ++++             +
```

## Error 7 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/././././././../../../../../⚙️operations/🧪️tests/🔬️unit/🦀️.rs:69)

```text
error[E0782]: expected a type, found a trait
  --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/././././././../../../../../⚙️operations/🧪️tests/🔬️unit/🦀️.rs:69:13
   |
69 |     assert!(MutationKind::inverse(&payload, &base).expect("valid retained mutation inverse fixture").is_empty(), "inverse of a no-op...
   |             ^^^^^^^^^^^^
   |
help: you can add the `dyn` keyword if you want a trait object
   |
69 |     assert!(<dyn MutationKind>::inverse(&payload, &base).expect("valid retained mutation inverse fixture").is_empty(), "inverse of a no-op add must have nothing to undo");
   |             ++++             +
```

## Error 8 (🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/././././././../../../../../⚙️operations/🧪️tests/🔬️unit/🦀️.rs:119)

```text
error[E0061]: this function takes 3 arguments but 2 arguments were supplied
   --> 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/././././././../../../../../⚙️operations/🧪️tests/🔬️unit/🦀️.rs:119:20
    |
119 | ... = crate::standards::v1::subsets::any::io::export::serializers::artifacts::txt::v_utf_8::any::VcsIntoTxt::serialize(&snapshot, &semio_os_kernel::io::io_mechanism::ArchiveChildren::empty()).aw...
    |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^------------------------------------------------------------------------- argument #3 of type `&mut IoRunControl<'_, '_>` is missing
    |
note: associated function defined here
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🚪️io/📦️packages/🦀️rust/../../🧭️io-mechanism/🦀️.rs:33:8
    |
 33 |     fn serialize(from: &S, children: &ArchiveChildren, control: &mut IoRunControl<'_ , '_>) -> impl std::future::Future<Output = Io...
    |        ^^^^^^^^^
help: provide the argument
    |
119 |     let exported = crate::standards::v1::subsets::any::io::export::serializers::artifacts::txt::v_utf_8::any::VcsIntoTxt::serialize(&snapshot, &semio_os_kernel::io::io_mechanism::ArchiveChildren::empty(), /* &mut IoRunControl<'_, '_> */).await.expect("dsl txt export");
    |                                                                                                                                                                                                            +++++++++++++++++++++++++++++++++
```
