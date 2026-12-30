# Late drift guard for atomic closures

Prepared while the admitted scoped typecheck is running. No source was changed for this adjustment.

In `🚉️land/🧺️batch/🟦️.ts`, immediately after the existing `landSettleSnapshotV1(seen)` / `landLateChangesV1(...)` statement and before `for(const row of ready)`, add:

```ts
  if(closed&&drifted!==undefined)return closureRefusal();
```

This returns through the existing `finally`, releasing area locks, and leaves ordinary batches unchanged. The existing final snapshot computes drift only for relevant nonignored inputs; refusing it is conservative and prevents an already observed later graph change from being merely logged after applying a closure.

Targeted test: build two matching-closure stages with a correctly receipted lock stage; the first staged TypeScript file imports an unstaged live `lib/c.ts`, and the lock has the current manifest-inventory hash and no selected Cargo source pins. Inject a `running` admission port that modifies `lib/c.ts` after the green cumulative judge but before the batch locks. Expect the closure batch to be refused and every staged target in live to keep its original bytes. Repeat without closure using the existing behavior test to establish ordinary-batch behavior is unaffected. Run this as a filtered pure fixture through `repo tools exec --light bun -- test --test-name-pattern ... <exact file>`, and rerun managed tests/typecheck on the resulting exact source.

Proposed test to append to the existing land suite after the current typecheck completes:

```ts
test("a closure refuses observed late graph drift before applying any member",scratch(async directory=>{
 const env=mini(directory),dependency="lib/c.ts";
 write(env.root,dependency,"export const c=1;\n");
 write(env.root,"lib/a.ts",'import {c} from "./c.ts"; export const a=c;\n');
 write(env.root,"lib/b.ts","export const b=1;\n");
 const input=sibling(env,directory,"s-input",{"lib/a.ts":'import {c} from "./c.ts"; export const a=c+1;\n'});
 const lock=sibling(env,directory,"s-lock",{"lib/b.ts":"export const b=2;\n"});
 const update=(stage:string,extra:Record<string,unknown>)=>{const file=join(stage,"stage.json"),value=JSON.parse(readFileSync(file,"utf8"));writeFileSync(file,JSON.stringify({...value,...extra}));};
 const closure=landClosureIdentityV1([landChangesetV1(input,env.limits)]);
 update(input,{closure});
 update(lock,{closure,sourcePins:{},manifestInventory:landHashV1(new TextEncoder().encode("[]")),after:["s-input"],requires:{"s-input":landStageReceiptV1(landChangesetV1(input,env.limits))}});
 let changed=false;
 const result=await landBatchV1(env.root,batchOf([input,lock]),{...stub,cacheDirectory:env.cache,now:inSlot,running:async()=>{if(!changed){changed=true;write(env.root,dependency,"export const c=3;\n");}return [];}},env.limits);
 expect(changed).toBe(true);
 expect(result.status).toBe("refused");
 expect(read(env.root,"lib/a.ts")).toBe('import {c} from "./c.ts"; export const a=c;\n');
 expect(read(env.root,"lib/b.ts")).toBe("export const b=1;\n");
}));
```

The test must first be run against the current implementation to confirm it exposes the missing guard; if the existing journal/snapshot semantics do not observe this specific mutation, adjust the fixture to produce an observed `landLateChangesV1` result rather than weakening the assertion.

The corrected fixture changes the dependency on the second admission query, after the cumulative judge. It was demonstrated red without the guard (landed) and green with the guard (refused, neither staged target changed). A separate follow-up should mutate the Cargo-manifest inventory after the judge and before locks, to exercise the retained inventory pin through the same admission path.
