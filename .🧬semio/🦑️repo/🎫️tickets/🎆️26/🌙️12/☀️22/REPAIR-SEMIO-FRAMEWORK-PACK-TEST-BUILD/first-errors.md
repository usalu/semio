# 🩹 First Errors of `semio-framework-pack` (tests)

Workspace `🧰️framework/Cargo.toml`, revision `tree-20261222T0000`, checked on g1-m02 at 2026-12-22T06:03:59Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path 🧰️framework/Cargo.toml --jobs 4 -p semio-framework-pack-http -p semio-framework-pack-intrinsic -p semio-framework-pack-schema-index -p semio-framework-pack-record -p semio-framework-pack-record-encode -p semio-framework-pack-record-encode-cursor -p semio-framework-pack-record-encode-cursor-tests -p semio-framework-pack-record-retained -p semio-framework-pack-record-retained-tests -p semio-framework-pack-intrinsic-media-laws -p semio-framework-pack-record-schema -p semio-framework-pack-record-preflight -p semio-framework-pack-format-retained -p semio-framework-pack-format -p semio-framework-pack-format-catalog -p semio-framework-pack -p semio-framework-pack-io -p semio-framework-pack-json-float -p semio-framework-pack-json-output-receiving -p semio-framework-pack-json-native-input -p semio-framework-pack-json-retained-schema -p semio-framework-pack-json -p semio-framework-pack-json-canonical -p semio-framework-pack-json-source-sink`

## Error 1 (🔨️modules/🎒️pack/📦️packages/🦀️rust/../../🧪️tests/🔬️record-laws/../../🌱️value/🧪️tests/📦️operation-pages/🦀️.rs:5)

```text
error[E0061]: this method takes 1 argument but 2 arguments were supplied
   --> 🔨️modules/🎒️pack/📦️packages/🦀️rust/../../🧪️tests/🔬️record-laws/../../🌱️value/🧪️tests/📦️operation-pages/🦀️.rs:5:18
    |
  5 | ...   if owner.close_one(1, 4096).unwrap() == semio_framework_replication_codec::io::binary::operation_bytes::OperationByteCloseSte...
    |                ^^^^^^^^^ -  ---- unexpected argument #2 of type `{integer}`
    |                          |
    |                          expected `&mut RetainedAllocationEffect<'_>`, found integer
    |
note: method defined here
   --> 🔨️modules/📡️replication/⚙️codec/📦️packages/🦀️rust/../../../🚪️io/💾️binary/📦️bytes/🦀️.rs:118:12
    |
118 |     pub fn close_one(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> semio_framework_value::Retaine...
    |            ^^^^^^^^^
help: remove the extra argument
    |
  5 -         if owner.close_one(1, 4096).unwrap() == semio_framework_replication_codec::io::binary::operation_bytes::OperationByteCloseStep::Complete { break; }
  5 +         if owner.close_one(/* &mut RetainedAllocationEffect<'_> */).unwrap() == semio_framework_replication_codec::io::binary::operation_bytes::OperationByteCloseStep::Complete { break; }
    |
```

## Error 2 (🔨️modules/🎒️pack/📦️packages/🦀️rust/../../🧪️tests/🔬️record-laws/../../🌱️value/🧪️tests/📦️operation-pages/🦀️.rs:5)

```text
error[E0599]: no method named `unwrap` found for struct `RetainedWorkOutcome<T, E>` in the current scope
 --> 🔨️modules/🎒️pack/📦️packages/🦀️rust/../../🧪️tests/🔬️record-laws/../../🌱️value/🧪️tests/📦️operation-pages/🦀️.rs:5:37
  |
5 | ...   if owner.close_one(1, 4096).unwrap() == semio_framework_replication_codec::io::binary::operation_bytes::OperationByteCloseStep:...
  |                                   ^^^^^^ method not found in `RetainedWorkOutcome<OperationByteCloseStep>`
  |
help: one of the expressions' fields has a method of the same name
  |
5 |         if owner.close_one(1, 4096).result.unwrap() == semio_framework_replication_codec::io::binary::operation_bytes::OperationByteCloseStep::Complete { break; }
  |                                     +++++++
```

## Error 3 (🔨️modules/🎒️pack/📦️packages/🦀️rust/../../🧪️tests/🔬️record-laws/../../🌱️value/🧪️tests/📦️operation-pages/🦀️.rs:170)

```text
error[E0061]: this method takes 1 argument but 2 arguments were supplied
   --> 🔨️modules/🎒️pack/📦️packages/🦀️rust/../../🧪️tests/🔬️record-laws/../../🌱️value/🧪️tests/📦️operation-pages/🦀️.rs:170:33
    |
170 |     for _ in 0..17000{if source.close_one(1,4096).unwrap()==OperationByteCloseStep::Complete{break;}}
    |                                 ^^^^^^^^^ - ---- unexpected argument #2 of type `{integer}`
    |                                           |
    |                                           expected `&mut RetainedAllocationEffect<'_>`, found integer
    |
note: method defined here
   --> 🔨️modules/📡️replication/⚙️codec/📦️packages/🦀️rust/../../../🚪️io/💾️binary/📦️bytes/🦀️.rs:118:12
    |
118 |     pub fn close_one(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> semio_framework_value::Retaine...
    |            ^^^^^^^^^
help: remove the extra argument
    |
170 -     for _ in 0..17000{if source.close_one(1,4096).unwrap()==OperationByteCloseStep::Complete{break;}}
170 +     for _ in 0..17000{if source.close_one(/* &mut RetainedAllocationEffect<'_> */).unwrap()==OperationByteCloseStep::Complete{break;}}
    |
```

## Error 4 (🔨️modules/🎒️pack/📦️packages/🦀️rust/../../🧪️tests/🔬️record-laws/../../🌱️value/🧪️tests/📦️operation-pages/🦀️.rs:170)

```text
error[E0599]: no method named `unwrap` found for struct `RetainedWorkOutcome<T, E>` in the current scope
   --> 🔨️modules/🎒️pack/📦️packages/🦀️rust/../../🧪️tests/🔬️record-laws/../../🌱️value/🧪️tests/📦️operation-pages/🦀️.rs:170:51
    |
170 |     for _ in 0..17000{if source.close_one(1,4096).unwrap()==OperationByteCloseStep::Complete{break;}}
    |                                                   ^^^^^^ method not found in `RetainedWorkOutcome<OperationByteCloseStep>`
    |
help: one of the expressions' fields has a method of the same name
    |
170 |     for _ in 0..17000{if source.close_one(1,4096).result.unwrap()==OperationByteCloseStep::Complete{break;}}
    |                                                   +++++++
```

## Error 5 (🔨️modules/🎒️pack/📦️packages/🦀️rust/../../🧪️tests/🔬️record-laws/../../🌱️value/🧪️tests/📦️operation-pages/🦀️.rs:269)

```text
error[E0061]: this method takes 1 argument but 2 arguments were supplied
   --> 🔨️modules/🎒️pack/📦️packages/🦀️rust/../../🧪️tests/🔬️record-laws/../../🌱️value/🧪️tests/📦️operation-pages/🦀️.rs:269:154
    |
269 | ...observe_backing(||scratch.retire_one(items,bytes).unwrap());assert_eq!(step,(false,0,0));assert_eq!((requested,released),(0,0));...
    |                              ^^^^^^^^^^ ----- ----- unexpected argument #2 of type `{integer}`
    |                                         |
    |                                         expected `&mut RetainedAllocationEffect<'_>`, found integer
    |
note: method defined here
   --> 🔨️modules/🎒️pack/🌱️value/🛫️encode/📦️packages/🦀️rust/../../🧭️symbols/🦀️.rs:117:9
    |
117 |  pub fn retire_one(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<(bool,usize,usize),ValueError>{
    |         ^^^^^^^^^^
help: remove the extra argument
    |
269 -  let backing=scratch.allocated_bytes();for(items,bytes)in[(0,4096),(1,0)]{let(step,requested,released)=crate::test_allocation::observe_backing(||scratch.retire_one(items,bytes).unwrap());assert_eq!(step,(false,0,0));assert_eq!((requested,released),(0,0));assert_eq!(scratch.len().unwrap(),expected.len());assert_eq!(scratch.allocated_bytes(),backing);}
269 +  let backing=scratch.allocated_bytes();for(items,bytes)in[(0,4096),(1,0)]{let(step,requested,released)=crate::test_allocation::observe_backing(||scratch.retire_one(/* &mut RetainedAllocationEffect<'_> */).unwrap());assert_eq!(step,(false,0,0));assert_eq!((requested,released),(0,0));assert_eq!(scratch.len().unwrap(),expected.len());assert_eq!(scratch.allocated_bytes(),backing);}
    |
```

## Error 6 (🔨️modules/🎒️pack/📦️packages/🦀️rust/../../🧪️tests/🔬️record-laws/../../🌱️value/🧪️tests/📦️operation-pages/🦀️.rs:270)

```text
error[E0061]: this method takes 1 argument but 2 arguments were supplied
   --> 🔨️modules/🎒️pack/📦️packages/🦀️rust/../../🧪️tests/🔬️record-laws/../../🌱️value/🧪️tests/📦️operation-pages/🦀️.rs:270:134
    |
270 | ...::observe_backing(||scratch.retire_one(1,4096).unwrap());assert_eq!(requested,0);assert_eq!(released,bytes);assert!(items<=1&&re...
    |                                ^^^^^^^^^^ - ---- unexpected argument #2 of type `{integer}`
    |                                           |
    |                                           expected `&mut RetainedAllocationEffect<'_>`, found integer
    |
note: method defined here
   --> 🔨️modules/🎒️pack/🌱️value/🛫️encode/📦️packages/🦀️rust/../../🧭️symbols/🦀️.rs:117:9
    |
117 |  pub fn retire_one(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<(bool,usize,usize),ValueError>{
    |         ^^^^^^^^^^
help: remove the extra argument
    |
270 -  let mut retired=0;for _ in 0..1000{let((progress,items,bytes),requested,released)=crate::test_allocation::observe_backing(||scratch.retire_one(1,4096).unwrap());assert_eq!(requested,0);assert_eq!(released,bytes);assert!(items<=1&&released<=4096);assert!(scratch.len().is_err());retired+=bytes;if !progress{break;}}
270 +  let mut retired=0;for _ in 0..1000{let((progress,items,bytes),requested,released)=crate::test_allocation::observe_backing(||scratch.retire_one(/* &mut RetainedAllocationEffect<'_> */).unwrap());assert_eq!(requested,0);assert_eq!(released,bytes);assert!(items<=1&&released<=4096);assert!(scratch.len().is_err());retired+=bytes;if !progress{break;}}
    |
```

## Error 7 (🔨️modules/🎒️pack/📦️packages/🦀️rust/../../🧪️tests/🔬️record-laws/../../🌱️value/🧪️tests/📦️operation-pages/🦀️.rs:275)

```text
error[E0061]: this method takes 1 argument but 2 arguments were supplied
   --> 🔨️modules/🎒️pack/📦️packages/🦀️rust/../../🧪️tests/🔬️record-laws/../../🌱️value/🧪️tests/📦️operation-pages/🦀️.rs:275:172
    |
275 | ...::observe_backing(||scratch.retire_one(1,4096).unwrap());assert_eq!(requested,0);assert_eq!(released,bytes);assert!(items<=1&&re...
    |                                ^^^^^^^^^^ - ---- unexpected argument #2 of type `{integer}`
    |                                           |
    |                                           expected `&mut RetainedAllocationEffect<'_>`, found integer
    |
note: method defined here
   --> 🔨️modules/🎒️pack/🌱️value/🛫️encode/📦️packages/🦀️rust/../../🧭️symbols/🦀️.rs:117:9
    |
117 |  pub fn retire_one(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<(bool,usize,usize),ValueError>{
    |         ^^^^^^^^^^
help: remove the extra argument
    |
275 -  let backing=scratch.allocated_bytes();let mut retired=0;for _ in 0..1000{let((progress,items,bytes),requested,released)=crate::test_allocation::observe_backing(||scratch.retire_one(1,4096).unwrap());assert_eq!(requested,0);assert_eq!(released,bytes);assert!(items<=1&&released<=4096);retired+=bytes;if !progress{break;}}assert_eq!(retired,backing);assert_eq!(scratch.allocated_bytes(),0);
275 +  let backing=scratch.allocated_bytes();let mut retired=0;for _ in 0..1000{let((progress,items,bytes),requested,released)=crate::test_allocation::observe_backing(||scratch.retire_one(/* &mut RetainedAllocationEffect<'_> */).unwrap());assert_eq!(requested,0);assert_eq!(released,bytes);assert!(items<=1&&released<=4096);retired+=bytes;if !progress{break;}}assert_eq!(retired,backing);assert_eq!(scratch.allocated_bytes(),0);
    |
```

## Error 8 (🔨️modules/🎒️pack/📦️packages/🦀️rust/../../🧪️tests/🔬️record-laws/../../🌱️value/🧪️tests/📦️operation-pages/🦀️.rs:278)

```text
error[E0061]: this method takes 1 argument but 2 arguments were supplied
   --> 🔨️modules/🎒️pack/📦️packages/🦀️rust/../../🧪️tests/🔬️record-laws/../../🌱️value/🧪️tests/📦️operation-pages/🦀️.rs:278:172
    |
278 | ...::observe_backing(||scratch.retire_one(1,4096).unwrap());assert_eq!(requested,0);assert_eq!(released,bytes);assert!(items<=1&&re...
    |                                ^^^^^^^^^^ - ---- unexpected argument #2 of type `{integer}`
    |                                           |
    |                                           expected `&mut RetainedAllocationEffect<'_>`, found integer
    |
note: method defined here
   --> 🔨️modules/🎒️pack/🌱️value/🛫️encode/📦️packages/🦀️rust/../../🧭️symbols/🦀️.rs:117:9
    |
117 |  pub fn retire_one(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<(bool,usize,usize),ValueError>{
    |         ^^^^^^^^^^
help: remove the extra argument
    |
278 -  let backing=scratch.allocated_bytes();let mut retired=0;for _ in 0..1000{let((progress,items,bytes),requested,released)=crate::test_allocation::observe_backing(||scratch.retire_one(1,4096).unwrap());assert_eq!(requested,0);assert_eq!(released,bytes);assert!(items<=1&&released<=4096);retired+=bytes;if !progress{break;}}assert_eq!(retired,backing);assert_eq!(scratch.allocated_bytes(),0);
278 +  let backing=scratch.allocated_bytes();let mut retired=0;for _ in 0..1000{let((progress,items,bytes),requested,released)=crate::test_allocation::observe_backing(||scratch.retire_one(/* &mut RetainedAllocationEffect<'_> */).unwrap());assert_eq!(requested,0);assert_eq!(released,bytes);assert!(items<=1&&released<=4096);retired+=bytes;if !progress{break;}}assert_eq!(retired,backing);assert_eq!(scratch.allocated_bytes(),0);
    |
```
