# Tests that create a promise nobody awaits (27 Dec)

Script: `unawaited-tests.ts` (TypeScript checker; a type with `then`). Bun itself waits for `.resolves`/`.rejects` and for an async function given to `toThrow` (tried), so those do not count.

**Covered:** every test file of `🧰️framework/🛍️products/🦑️repo` and `🧰️framework/🔨️modules/🏃️process` (6108 files), plus the first 2000 of the rest of `🧰️framework`. Not covered: the remainder of `🧰️framework`, and the folders outside it. It took about 20 minutes on this loaded machine, more than the 10 asked for.

## Certain (2): the assertion can never fail

- `L/🏗️build/🗄️cas/🚦️guard/🧪️tests/🟦️.ts:70` `expect(guards[1]!.watermark.tick()).not.toBe(first)`
- `L/🏗️build/🧊️revision/🧪️tests/🟦️.ts:331` `expect(readCasPinsV1(cas.root,Date.now())).toBeDefined()`

## Possible (120): a promise left alone

| group | count |
|---|---|
| server stop | 52 |
| other | 25 |
| fire and forget on a port or queue (.offer/.accept/.put/start) | 22 |
| .then(…) that only records the outcome | 17 |
| ledger.run of a body that throws | 4 |

### ledger.run of a body that throws (4)

- `P/📦️artifacts/💾️cache/🧪️tests/🟦️.ts:70` `ledger.run("read",async()=>{throw marker;});`
- `L/⚡️caching/🦀️cargo/📦️units/🏗️compiler/💾️state/🧪️tests/🟦️.ts:66` `ledger.run("read",async()=>{throw failure;});`
- `L/⚡️caching/🦀️cargo/📦️units/🏗️compiler/💾️state/🧪️tests/🟦️.ts:71` `ledger.run("read",async()=>{await barrier;throw first;});`
- `L/⚡️caching/🦀️cargo/📦️units/🏗️compiler/💾️state/🧪️tests/🟦️.ts:71` `ledger.run("read",async()=>{throw undefined;});`

### .then(…) that only records the outcome (17)

- `L/🏗️build/🚉️land/🎭️stage-run/🎰️pool/🧪️tests/🟦️.ts:21` `ended.then(stop,stop);`
- `P/📦️artifacts/🏗️native-build/🎟️admission/🧪️tests/🔓️tokens/🟦️.ts:27` `pool.acquire().then(()=>undefined,()=>undefined);`
- `P/📦️artifacts/🏗️native-build/💾️storage/🧹️cleanup/📥️operation/🧪️tests/🟦️.ts:13` `closing.then(()=>settled=true,()=>settled=true);`
- `P/📦️artifacts/🏗️native-build/💾️storage/🧹️cleanup/📥️operation/🧪️tests/🟦️.ts:22` `closing.then(()=>settled=true,()=>settled=true);`
- `P/📦️artifacts/🏗️native-build/💾️storage/🧹️cleanup/📥️operation/🧪️tests/🟦️.ts:24` `closing.then(()=>settled=true,()=>settled=true);`
- `P/📦️artifacts/🏗️native-build/🔒️lease/🧪️tests/🔐️custody/🟦️.ts:71` `waiting.then(()=>{settled=true;},()=>{settled=true;});`
- `P/🧪️testing/🟨️bun/📁️files/🧪️tests/🟦️.ts:47` `work.then(()=>settled=true,()=>settled=true);`
- `L/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/⏳️phase/🧪️tests/🟦️.ts:17` `body.then(()=>finished=true,()=>finished=true);`
- `L/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📏️headroom/🧪️tests/🔁️revalidation/🍎️withdrawn-cleanup-recheck/🟦️.ts:35` `queued.then(()=>{for(const barrier of barriers)barrier.reject(Error("Expected queued recov`
- `L/⚡️caching/🦀️cargo/🗃️unit-cache/🛰️fleet/🧪️tests/⚡️pipeline/🟦️.ts:50` `work.then(result=>{finished=true;value=result;},error=>{finished=true;failure=error;});`
- `L/🏗️build/🌡️host-capacity/🧪️tests/🚪️root-command/🟦️.ts:26` `promise.then(result=>{done=true;value=result;},error=>{done=true;failure=error;});`
- `L/🏗️build/🏡️resident/🧪️tests/🌐️host/🟦️.ts:255` `h.service.closed.then(reason=>exits.push(reason));`
- `L/🏗️build/🏡️resident/🧪️tests/🌐️host/🟦️.ts:385` `h.service.closed.then(reason=>exits.push(reason));`
- `L/🏗️build/🏡️resident/🧪️tests/🌐️host/🟦️.ts:393` `h.service.closed.then(reason=>exits.push(reason));`
- `L/🏗️build/🏡️resident/🧪️tests/🌐️host/🟦️.ts:612` `h.service.closed.then(reason=>exits.push(reason));`
- `L/🏗️build/🏡️resident/🧪️tests/🌐️host/🟦️.ts:619` `h.service.closed.then(reason=>exits.push(reason));`
- `L/🏗️build/🔧️tools/🏗️bazel/🌡️host-capacity/🧪️tests/🚦️width/🟦️.ts:23` `gate.enter(value as string,controller.signal).then(()=>{started.add(value as string);},()=`

### fire and forget on a port or queue (.offer/.accept/.put/start) (22)

- `L/⚡️caching/🕸️graph/🔏️seal/🎯️selection/📥️scope/🧪️tests/🟦️.ts:80` `lifetime.accept(async()=>0);`
- `L/⚡️caching/🕸️graph/🔏️seal/🎯️selection/📥️scope/🧪️tests/🟦️.ts:81` `owner.accept(async()=>0);`
- `L/🏗️build/🏡️resident/🧪️tests/⏳️queue-progress/🟦️.ts:95` `start("first");`
- `L/🏗️build/🏡️resident/🧪️tests/⏳️queue-progress/🟦️.ts:95` `start("second");`
- `L/🏗️build/🏡️resident/🧪️tests/⏳️queue-progress/🟦️.ts:96` `start(row.name,row.priority,row.name==="cancelled"?cancel.signal:controller.signal);`
- `L/🏗️build/🏡️resident/🧪️tests/⏳️queue-progress/🟦️.ts:112` `start("first");`
- `L/🏗️build/🏡️resident/🧪️tests/⏳️queue-progress/🟦️.ts:112` `start("second");`
- `L/🏗️build/🏡️resident/🧪️tests/⏳️queue-progress/🟦️.ts:112` `start("cancel",cancel.signal);`
- `L/🏗️build/🏡️resident/🧪️tests/⏳️queue-progress/🟦️.ts:113` `start("third");`
- `L/🏗️build/🏡️resident/🧪️tests/⏳️queue-progress/🟦️.ts:155` `start("heavy",heavy.signal);`
- `L/🏗️build/🕸️graph/🕰️generations/✂️cutoff/🧪️tests/🌑️epoch/🟦️.ts:88` `store.put(shard,"");`
- `L/🏗️build/🕸️graph/🕰️generations/✂️cutoff/🧪️tests/🌑️epoch/🟦️.ts:93` `store.put(shard,"");`
- `L/🏗️build/🕸️graph/🕰️generations/✂️cutoff/🧪️tests/🧾️vouch/🟦️.ts:88` `store.put(shard,"");`
- `L/🏗️build/🧠️memory/🧪️tests/🟦️.ts:386` `hold("one");`
- `L/🏗️build/🧠️memory/🧪️tests/🟦️.ts:386` `hold("two");`
- `L/🏗️build/🪪️graph-state/📦️project-records/🧪️tests/✂️after-cut/🟦️.ts:26` `second.offer(info);`
- `L/🏗️build/🪪️graph-state/📦️project-records/🧪️tests/✂️after-cut/🟦️.ts:27` `second.offer(info);`
- `L/🏗️build/🪪️graph-state/📦️project-records/🧪️tests/🟦️.ts:96` `a.offer(infoA);`
- `L/🏗️build/🪪️graph-state/📦️project-records/🧪️tests/🟦️.ts:97` `a.offer(infoA);`
- `L/🏗️build/🪪️graph-state/📦️project-records/🧪️tests/🟦️.ts:103` `a.offer(infoA);`
- `L/🏗️build/🪪️graph-state/📦️project-records/🧪️tests/🟦️.ts:114` `port.offer(info);`
- `L/🏗️build/🪪️graph-state/📦️project-records/🧪️tests/🟦️.ts:115` `port.offer(info);`

### other (25)

- `P/🏗️build/🌡️host-capacity/🛡️warden/📸️pressure-checkpoint/🧪️tests/🟦️.test.ts:13` `checkpoint(sample(90000+row.offset,row.level as never,row.trigger) as never);`
- `P/🏗️build/🌡️host-capacity/🛡️warden/📸️pressure-checkpoint/🧪️tests/🟦️.test.ts:19` `quiet(checkpoint(sample(90000,"guard","available") as never));`
- `P/🏗️build/🌡️host-capacity/🛡️warden/📸️pressure-checkpoint/🧪️tests/🟦️.test.ts:19` `quiet(checkpoint(sample(91000,"danger","critical") as never));`
- `P/🏗️build/🌡️host-capacity/🛡️warden/📸️pressure-checkpoint/🧪️tests/🟦️.test.ts:19` `quiet(checkpoint(sample(92000,"danger","swap") as never));`
- `P/🏗️build/🌡️host-capacity/🛡️warden/📸️pressure-checkpoint/🧪️tests/🟦️.test.ts:19` `quiet(checkpoint(sample(93000,"calm",null) as never));`
- `P/🏗️build/🎟️capacity/🧪️tests/🪆️scope/👷️child/🟦️.ts:21` `withCompilerCapacityScopeV1({request:{kind:"whole-host"},directory,control:phase},async()=`
- `P/📦️artifacts/💾️cache/🧪️tests/🟦️.ts:452` `parent.publishBinding(expectation,target);`
- `P/🧪️testing/🟨️bun/🧯️ceiling/🧪️tests/🟦️.ts:45` `lifted!(7,reason=>terminated.push(reason))();`
- `P/🧪️testing/🟨️bun/🧯️ceiling/🧪️tests/🟦️.ts:52` `release();`
- `L/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/⏳️phase/🧪️tests/🟦️.ts:17` `withIssuedResourceOperationV1(born,async()=>{});`
- `L/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🧪️tests/📦️child/🟦️.ts:20` `owner.close();`
- `L/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🧪️tests/🟦️.ts:35` `actual.admit({mode:"recheck",requestBytes:0});`
- `L/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🧪️tests/🟦️.ts:35` `actual.admit({mode:"commit",requestBytes:0});`
- `L/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🧪️tests/🟦️.ts:35` `actual.admit({mode:"reserve",requestBytes:row.filesystemBytes});`
- `L/⚡️caching/🦀️cargo/📦️units/📥️descriptor/💾️cache/🧪️tests/🟦️.ts:23` `module.withRustUnitDescriptorExclusiveV2(root,"prototype",leases,actual,async()=>{});`
- `L/⚡️caching/🦀️cargo/🗃️unit-cache/🛰️fleet/📮️registry/🧪️tests/🟦️.ts:89` `sweepSpoolsV1(sweeping);`
- `L/🏗️build/📈️progress-rate/🧪️tests/🟦️.ts:84` `Bun.write(join(directory,"bad.json"),"{");`
- `L/🏗️build/🧠️memory/🦶️footprint/🧪️tests/🫀️live/🟦️.ts:65` `time.sleep(milliseconds);`
- `L/🏗️build/🪪️graph-state/🙋️wanted/🧪️tests/📖️read/🟦️.ts:258` `time.sleep(milliseconds);`
- `L/🏗️build/🪪️graph-state/🙋️wanted/🧪️tests/📖️read/🟦️.ts:264` `time.sleep(3000);`
- `L/🏗️build/🪪️graph-state/🙋️wanted/🧪️tests/📖️read/🟦️.ts:303` `time.sleep(60_000*40);`
- `L/🏗️build/🪪️graph-state/🙋️wanted/🧪️tests/📖️read/🟦️.ts:303` `time.sleep(milliseconds);`
- `L/🧪️tests/🧱️root-clean-scaffold-source/🟦️.ts:220` `new ownerModule.CleanMechanismNewScript(root, root, invocation).run([vector.kind, vector.o`
- `🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧪️tests/🔬️profile.ts:29` `watchProfileRequestV1(state,controller.signal);`
- `🛍️products/🦑️repo/🔨️modules/🧪️test/🧪️tests/🔌️adapter-invocation/🟦️.ts:22` `issued.withIssuedResourceOperationV1(ctx.phaseControl,async()=>{await new Promise<void>(do`

### server stop (52)

Harmless as a rule: `L/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🎟️work-claim/🧪️tests/🔗️wiring/🟦️.ts`, `L/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🧪️tests/🟦️.ts`, `L/⚡️caching/🦀️cargo/🗃️unit-cache/🛰️fleet/📮️registry/🧪️tests/🟦️.ts`, `L/⚡️caching/🦀️cargo/🗃️unit-cache/🛰️fleet/🧪️tests/🟦️.ts`, `L/⚡️caching/🦀️cargo/🗃️unit-cache/🧪️tests/⌛️slot-deadline/🟦️.ts`, `L/🏗️build/🌐️remote-cache/🔌️keep-alive/🚇️relay/🧪️tests/🟦️.ts`, `L/🏗️build/🌐️remote-cache/🛰️fleet/🧪️tests/🟦️.ts`, `L/🏗️build/🌐️remote-cache/🧪️tests/🟦️.ts`, `L/🏗️build/🌐️remote-cache/🪞️mirror/🧪️tests/🟦️.ts`, `L/🏗️build/🌐️remote-execution/📊️status/🛑️cancellation/🧪️tests/🟦️.test.ts`, `L/🏗️build/🌐️remote-execution/🚀️offload/🧪️tests/cache-health-attempt.test.ts`, `L/🏗️build/🌐️remote-execution/🚀️offload/🧪️tests/cache-health-retry.test.ts`, `L/🏗️build/🌐️remote-execution/🚀️offload/🧪️tests/cache-health.test.ts`, `L/🏗️build/🌐️remote-execution/🚀️offload/🧪️tests/🔐️write-denied/🟦️.ts`, `L/🏗️build/🌐️remote-execution/🚀️offload/🧪️tests/🟦️.ts`, `L/🏗️build/🌐️remote-execution/🚀️offload/🧪️tests/🤝️eligible/🟦️.ts`, `L/🏗️build/🌐️remote-execution/🛰️sidecar/🧪️tests/🛟️handover-failed/🟦️.ts`, `L/🏗️build/🌐️remote-execution/🛰️sidecar/🧪️tests/🤝️handover/🟦️.ts`, `L/🏗️build/🔧️tools/🐙️semio/🧪️tests/🟦️.ts`, `L/🏗️build/🔬️test-file/🧪️tests/🈵️store-full/🟦️.ts`, `L/🏗️build/🪪️graph-state/📦️project-records/🧪️tests/🚥️lookup-fault/🟦️.ts`, `L/🧪️testing/🔬️slice-lab/🏠️home/🧪️tests/🟦️.ts`, `🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🧪️tests/🧭️cli/🟦️.ts`, `🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/👷️worker-status/🤖️assistants/🧪️install.test.ts`
