# 🩹 First Errors of `semio-framework-replication-edit` (tests)

Workspace `🧰️framework/Cargo.toml`, revision `tree-20261222T0000`, checked on g1-m02 at 2026-12-22T06:04:32Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path 🧰️framework/Cargo.toml --jobs 4 -p semio-framework-mesh-component-references -p semio-framework-mesh-model -p semio-framework-mesh-engine -p semio-framework-filesystem-workspace -p semio-framework-source-projection -p semio-framework-intrinsic-size -p semio-framework-geometry-primitives -p semio-framework-geometry-vector -p semio-framework-geometry-bulge -p semio-framework-geometry -p semio-framework-geometry-solids -p semio-framework-geometry-skeleton -p semio-framework-compiler -p semio-framework-replication-conflict -p semio-framework-replication-codec -p semio-framework-replication-error -p semio-framework-replication-ids -p semio-framework-replication-edit -p semio-framework-replication-mutation -p semio-framework-replication-mutation-messages -p semio-framework-replication-mutation-messages-tests -p semio-framework-mutation-diff -p semio-framework-replication-retained-diagnostic -p semio-framework-replication-retained-span`

## Error 1 (🔨️modules/📡️replication/🎮️mutation/✏️edit/📦️packages/🦀️rust/../../🧪️testing/🧬️retained-sources/🦀️.rs:39)

```text
error[E0277]: the trait bound `E: From<JsonBorrowError>` is not satisfied
   --> 🔨️modules/📡️replication/🎮️mutation/✏️edit/📦️packages/🦀️rust/../../🧪️testing/🧬️retained-sources/🦀️.rs:39:2
    |
 39 |  drive::drive_reply(grant,WORK,progress,call)
    |  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ the trait `From<JsonBorrowError>` is not implemented for `E`
    |
note: required by a bound in `drive_reply`
   --> 🔨️modules/🌱️value/🧬️retained-clone/🔗️source/🧪️testing/📦️packages/🦀️rust/../../🦀️.rs:246:40
    |
246 | pub fn drive_reply<T:'static,E:'static+From<ValueError>>(grant:RetainedCloneGrant,units:u64,progress:impl Fn(&Result<T,E>)->Retaine...
    |                                        ^^^^^^^^^^^^^^^^ required by this bound in `drive_reply`
help: consider further restricting type parameter `E` with trait `From`
    |
 37 | pub(crate) fn replied<T:'static,E:'static + std::convert::From<semio_framework_value::ValueError>>(grant:RetainedCloneGrant,progress:impl Fn(&Result<T,E>)->RetainedCloneProgress,call:impl for<'r> FnMut(&mut RetainedAllocationEffect<'_>,OriginalEffectReply<'r,T,E>,bool)->Result<OriginalEffectReplyComplete<'r,T,E>,ValueError>)->RetainedWorkOutcome<T,E>{
    |                                           +++++++++++++++++++++++++++++++++++++++++++++++++++++++
```

## Error 2 (🔨️modules/📡️replication/🎮️mutation/✏️edit/📦️packages/🦀️rust/../../../../🚪️io/📝️text/🧵️canonical/🔏️seal/🧪️tests/🦀️.rs:154)

```text
error[E0502]: cannot borrow `owner` as immutable because it is also borrowed as mutable
   --> 🔨️modules/📡️replication/🎮️mutation/✏️edit/📦️packages/🦀️rust/../../../../🚪️io/📝️text/🧵️canonical/🔏️seal/🧪️tests/🦀️.rs:154:182
    |
154 | ....unwrap();stepped(&mut owner,grant(RetirementDemand{copy_bytes:work,capacity_bytes:owner.next_capacity_byte_demand(work).unwrap(...
    |              ------- ---------- mutable borrow occurs here                            ^^^^^ immutable borrow occurs here
    |              |
    |              mutable borrow later used by call
```

## Error 3 (🔨️modules/📡️replication/🎮️mutation/✏️edit/📦️packages/🦀️rust/../../../../🚪️io/📝️text/🧵️canonical/🔏️seal/🧪️tests/🦀️.rs:154)

```text
error[E0502]: cannot borrow `owner` as immutable because it is also borrowed as mutable
   --> 🔨️modules/📡️replication/🎮️mutation/✏️edit/📦️packages/🦀️rust/../../../../🚪️io/📝️text/🧵️canonical/🔏️seal/🧪️tests/🦀️.rs:154:243
    |
154 | ...();stepped(&mut owner,grant(RetirementDemand{copy_bytes:work,capacity_bytes:owner.next_capacity_byte_demand(work).unwrap(),release_bytes:owner.ne...
    |       ------- ---------- mutable borrow occurs here                                                                                         ^^^^^ immutable borrow occurs here
    |       |
    |       mutable borrow later used by call
```

## Error 4 (🔨️modules/📡️replication/🎮️mutation/✏️edit/📦️packages/🦀️rust/../../../../🚪️io/📝️text/🧵️canonical/🔏️seal/🧪️tests/🦀️.rs:154)

```text
error[E0502]: cannot borrow `owner` as immutable because it is also borrowed as mutable
   --> 🔨️modules/📡️replication/🎮️mutation/✏️edit/📦️packages/🦀️rust/../../../../🚪️io/📝️text/🧵️canonical/🔏️seal/🧪️tests/🦀️.rs:154:291
    |
154 | ...();stepped(&mut owner,grant(RetirementDemand{copy_bytes:work,capacity_bytes:owner.next_capacity_byte_demand(work).unwrap(),release_bytes:owner.next_release_byte_demand().unwrap(),depth:owner.ne...
    |       ------- ---------- mutable borrow occurs here                                                                                                                                         ^^^^^ immutable borrow occurs here
    |       |
    |       mutable borrow later used by call
```
