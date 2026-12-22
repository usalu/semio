# 🩹 First Errors of `semio-s-plugin-energy-engine-precompute` (tests)

Workspace `✏️s/🔌️plugins/🔋️energy/Cargo.toml`, revision `tree-20261221T0000`, checked on g1-m02 at 2026-12-21T04:05:22Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path ✏️s/🔌️plugins/🔋️energy/Cargo.toml --jobs 4 -p semio-s-plugin-energy-engine-curves -p semio-s-plugin-energy-engine-metrics -p semio-s-plugin-energy-engine-site -p semio-s-plugin-energy-engine-sizing -p semio-s-plugin-energy-engine-geometry -p semio-s-plugin-energy-engine-output -p semio-s-plugin-energy-engine-air-exchange -p semio-s-plugin-energy-engine-model -p semio-s-plugin-energy-engine-terminal -p semio-s-plugin-energy-engine-num -p semio-s-plugin-energy-engine-solar-thermal -p semio-s-plugin-energy-engine-hvac-topo -p semio-s-plugin-energy-engine-schedule -p semio-s-plugin-energy-engine-dispatch -p semio-s-plugin-energy-engine-error -p semio-s-plugin-energy-engine-shw -p semio-s-plugin-energy-engine-comfort -p semio-s-plugin-energy-engine-room-air -p semio-s-plugin-energy-engine-precompute -p semio-s-plugin-energy-engine-sim-restore -p semio-s-plugin-energy-engine-sim-wire -p semio-s-plugin-energy-engine-sim -p semio-s-plugin-energy-engine-sim-unit-tests -p semio-s-plugin-energy-engine-sim-retirement`

## Error 1 (🔨️modules/⚡️simulation/⚙️engine/🧠️precompute/♻️retirement/🧪️tests/🦀️.rs:15)

```text
error[E0308]: mismatched types
  --> 🔨️modules/⚡️simulation/⚙️engine/🧠️precompute/♻️retirement/🧪️tests/🦀️.rs:15:498
   |
15 | ...tep)=close.begin_granted(&mut original,denied).result.unwrap(){step}else{close.step_granted(denied).result.unwrap()}).result;if s...
   |               -------------               ^^^^^^ expected `&mut RetainedAllocationEffect<'_>`, found `RetainedCloneGrant`
   |               |
   |               arguments to this method are incorrect
   |
note: method defined here
  --> 🧰️framework/🔨️modules/🌱️value/🧬️retained-clone/🔗️source/📦️packages/🦀️rust/../../../♻️close/🦀️.rs:42:11
```

## Error 2 (🔨️modules/⚡️simulation/⚙️engine/🧠️precompute/♻️retirement/🧪️tests/🦀️.rs:15)

```text
error[E0061]: this method takes 2 arguments but 1 argument was supplied
  --> 🔨️modules/⚡️simulation/⚙️engine/🧠️precompute/♻️retirement/🧪️tests/🦀️.rs:15:538
   |
15 | ...ap(){step}else{close.step_granted(denied).result.unwrap()}).result;if step.progress()!=RetainedCloneProgress::default(){assert!(a...
   |                         ^^^^^^^^^^^^--------
   |                                     ||
   |                                     |expected `usize`, found `RetainedCloneGrant`
   |                                     argument #2 of type `&mut RetainedAllocationEffect<'_>` is missing
   |
note: method defined here
  --> 🧰️framework/🔨️modules/🌱️value/🧬️retained-clone/🔗️source/📦️packages/🦀️rust/../../../♻️close/🦀️.rs:47:11
help: provide the argument
   |
15 -    for axis in 0..5{let mut denied=full;match axis{0=>denied.maximum_items=0,1 if demand.copy_bytes>0=>denied.maximum_copy_bytes-=1,2 if demand.capacity_bytes>0=>denied.maximum_capacity_bytes-=1,3 if demand.release_bytes>0=>denied.maximum_release_bytes-=1,4 if demand.depth>0=>denied.maximum_depth-=1,_=>continue};let before=original.as_ref().map(|o|(o.retained_wire_signature(),serde_json::to_vec(o).unwrap()));let(step,alloc,freed)=observed(||if let Some(step)=close.begin_granted(&mut original,denied).result.unwrap(){step}else{close.step_granted(denied).result.unwrap()}).result;if step.progress()!=RetainedCloneProgress::default(){assert!(axis==1&&step.progress().fits(denied),"only a divisible copy quote may shrink to the denied body");assert!(alloc<=step.progress().retained_capacity_bytes&&freed<=step.progress().released_bytes);break;}assert_eq!((alloc,freed),(0,0));assert_eq!(close.next_owner_demands::<PrecomputeBuilder>(original.is_some(),&None,body).unwrap(),demand);if let Some((signature,wire))=before{let held=original.as_ref().expect("denied original owner retained");assert_eq!(held.retained_wire_signature(),signature);assert_eq!(serde_json::to_vec(held).unwrap(),wire);}}
15 +    for axis in 0..5{let mut denied=full;match axis{0=>denied.maximum_items=0,1 if demand.copy_bytes>0=>denied.maximum_copy_bytes-=1,2 if demand.capacity_bytes>0=>denied.maximum_capacity_bytes-=1,3 if demand.release_bytes>0=>denied.maximum_release_bytes-=1,4 if demand.depth>0=>denied.maximum_depth-=1,_=>continue};let before=original.as_ref().map(|o|(o.retained_wire_signature(),serde_json::to_vec(o).unwrap()));let(step,alloc,freed)=observed(||if let Some(step)=close.begin_granted(&mut original,denied).result.unwrap(){step}else{close.step_granted(/* usize */, /* &mut RetainedAllocationEffect<'_> */).result.unwrap()}).result;if step.progress()!=RetainedCloneProgress::default(){assert!(axis==1&&step.progress().fits(denied),"only a divisible copy quote may shrink to the denied body");assert!(alloc<=step.progress().retained_capacity_bytes&&freed<=step.progress().released_bytes);break;}assert_eq!((alloc,freed),(0,0));assert_eq!(close.next_owner_demands::<PrecomputeBuilder>(original.is_some(),&None,body).unwrap(),demand);if let Some((signature,wire))=before{let held=original.as_ref().expect("denied original owner retained");assert_eq!(held.retained_wire_signature(),signature);assert_eq!(serde_json::to_vec(held).unwrap(),wire);}}
   |
```

## Error 3 (🔨️modules/⚡️simulation/⚙️engine/🧠️precompute/♻️retirement/🧪️tests/🦀️.rs:15)

```text
error[E0609]: no field `result` on type `RetainedWorkPoll<RetainedCloneStep, OriginalRetirementFailure>`
  --> 🔨️modules/⚡️simulation/⚙️engine/🧠️precompute/♻️retirement/🧪️tests/🦀️.rs:15:559
   |
15 | ....result.unwrap(){step}else{close.step_granted(denied).result.unwrap()}).result;if step.progress()!=RetainedCloneProgress::default...
   |                                                          ^^^^^^ unknown field
```

## Error 4 (🔨️modules/⚡️simulation/⚙️engine/🧠️precompute/♻️retirement/🧪️tests/🦀️.rs:16)

```text
error[E0308]: mismatched types
  --> 🔨️modules/⚡️simulation/⚙️engine/🧠️precompute/♻️retirement/🧪️tests/🦀️.rs:16:89
   |
16 | ...step)=close.begin_granted(&mut original,full).result.unwrap(){step}else{close.step_granted(full).result.unwrap()}).result;let pro...
   |                -------------               ^^^^ expected `&mut RetainedAllocationEffect<'_>`, found `RetainedCloneGrant`
   |                |
   |                arguments to this method are incorrect
   |
note: method defined here
  --> 🧰️framework/🔨️modules/🌱️value/🧬️retained-clone/🔗️source/📦️packages/🦀️rust/../../../♻️close/🦀️.rs:42:11
```

## Error 5 (🔨️modules/⚡️simulation/⚙️engine/🧠️precompute/♻️retirement/🧪️tests/🦀️.rs:16)

```text
error[E0061]: this method takes 2 arguments but 1 argument was supplied
  --> 🔨️modules/⚡️simulation/⚙️engine/🧠️precompute/♻️retirement/🧪️tests/🦀️.rs:16:127
   |
16 | ...rap(){step}else{close.step_granted(full).result.unwrap()}).result;let progress=step.progress();assert!(progress.fits(full));asser...
   |                          ^^^^^^^^^^^^------
   |                                      ||
   |                                      |expected `usize`, found `RetainedCloneGrant`
   |                                      argument #2 of type `&mut RetainedAllocationEffect<'_>` is missing
   |
note: method defined here
  --> 🧰️framework/🔨️modules/🌱️value/🧬️retained-clone/🔗️source/📦️packages/🦀️rust/../../../♻️close/🦀️.rs:47:11
help: provide the argument
   |
16 -    let(step,alloc,freed)=observed(||if let Some(step)=close.begin_granted(&mut original,full).result.unwrap(){step}else{close.step_granted(full).result.unwrap()}).result;let progress=step.progress();assert!(progress.fits(full));assert!(alloc<=progress.retained_capacity_bytes,"unpriced original cursor birth");assert!(freed<=progress.released_bytes,"unpriced original backing release");turns+=1;assert!(turns<100_000,"original precompute close stalled");
16 +    let(step,alloc,freed)=observed(||if let Some(step)=close.begin_granted(&mut original,full).result.unwrap(){step}else{close.step_granted(/* usize */, /* &mut RetainedAllocationEffect<'_> */).result.unwrap()}).result;let progress=step.progress();assert!(progress.fits(full));assert!(alloc<=progress.retained_capacity_bytes,"unpriced original cursor birth");assert!(freed<=progress.released_bytes,"unpriced original backing release");turns+=1;assert!(turns<100_000,"original precompute close stalled");
   |
```

## Error 6 (🔨️modules/⚡️simulation/⚙️engine/🧠️precompute/♻️retirement/🧪️tests/🦀️.rs:16)

```text
error[E0609]: no field `result` on type `RetainedWorkPoll<RetainedCloneStep, OriginalRetirementFailure>`
  --> 🔨️modules/⚡️simulation/⚙️engine/🧠️precompute/♻️retirement/🧪️tests/🦀️.rs:16:146
   |
16 | ...l).result.unwrap(){step}else{close.step_granted(full).result.unwrap()}).result;let progress=step.progress();assert!(progress.fits...
   |                                                          ^^^^^^ unknown field
```
