# Red rebaseline and boot-read tests (31 Dec)

Stage `rebaseline-tests-know-the-kept-rule-stage` (after `materialise-has-both-halves-stage`), joint job `rebaseline-joint-CHECK-ONLY-stage-6e3cbe4b-1798728133157`. Not landed, result not read.

## The seven red rebaseline tests
All outdated against `RebaselineEditCase` and the vectors (`🎣️tiers/🧪️tests/🧫️fixtures/🔣️.json`, "never published content ..."). Rust agreement in `🔁️replica/⚙️engine/🧪️tests/🦀️.rs`: exact for catch-up (1285), lifted retirement (1473), register lag, local-only files (content compare, 2095). Same rule, no exact twin: retire --undo, skipped head. No Rust test for "never published, newer than a moved head": schema and vector only.

## Boot reads
`⚓️durable`, `🧯️delete-breaker`, `🧵️module-hold` (a654c062bcc, 22 Dec) and `replica/🟦️.ts` (b6a1f16bd51, 25 Dec) read `Finding.properties.en.maxLength` while loading. The law (test of 20/21 Dec) holds. Repair: constant `🛡️resilience/📏️finding-bound`, tested equal to the schema.

## Found, not changed
1. TS `editedAfterRebaselineV1` (`🛬️materialise/🟦️.ts`) lacks Rust's "ordered restart ignores the applied row" (`⚙️engine/🦀️.rs` `edited_after_marker`); the schema does not state that rule either.
2. TS replica emits no `rebaseline-at-risk` confirmation hold, Rust does.
3. Schema prose of `RebaselineCase` still says a never-seen path is removed; `RebaselineEditCase` and `RebaselinePolicy` say it is kept when never published. `rebaselineVerdictV1` docstring likewise.
4. Rust test docstring near line 2095 states the old rule, its function asserts the new one.

## Second round (joint run 17:28: 14 green, 3 red): two TypeScript faults
The three situations with an opposite case are real faults, outside the files of the stage. Their corrected parts stay in the stage; the cases below are held out, to land with the repairs.

1. `🛬️materialise/🟦️.ts:179-180` `recordedContentsV1` compares `shortSha` (32 hex, `replica/🟦️.ts:3855`) with `pathJournalsV1` rows (16 hex, `🕳️blind-journal/🟦️.ts`): never equal, so only contents the current put head replaced count as published. A stale copy of a deleted file newer than the delete is taken as never published and published again. Rule: `RebaselineEditCase` (published, not on top: set back). Rust `event_knows` compares full ids. Repair: compare `sha256.slice(0,16)`. Same mismatch at `replica/🟦️.ts:2402`.
2. `🛬️materialise/🟦️.ts:590` exempts an untracked file holding replaced content from `lose`, so line 686 keeps no copy and it is overwritten without `lost/`. Rule: `RebaselineEditCase` / `BaseGuardCase` `set-back` (bytes kept). Rust `🛬️engine-follow/🦀️.rs:473` calls `keep_lost` for this case. Repair: set `older` when the exemption applies.

### Held-out cases
```ts
test("a lifted worker that skipped part of the head compares every head with its tree before it publishes anything",async()=>{
 const {tree,store,put,open,marker,published,lost,text}=await world();
 const b=await open();
 try{
  await put("q.txt","q before\n",-14000,null);await put("p.txt","p\n",-9000,null);await put("q.txt","q\n",-9000,sha("q before\n"));await put("r.txt","r\n",-9000,null);
  await followOnceV1(b);
  for(const name of ["q.txt","r.txt"]){const id=b.book.find(name)!;b.files.clearId(id);b.queue.removeId(id);}
  b.dirty=true;writeFileSync(join(tree,"q.txt"),"q before\n");rmSync(join(tree,"r.txt"));
  writeFileSync(join(tree,"new.txt"),"fresh\n");
  const lifted=formatHlcV1({ms:Date.now(),counter:0},"server");
  await writeRetirementV1(store,{version:1,originId:"b",by:"server",hlc:lifted,wallMs:Date.now(),reason:"",retired:false,probation:{untilMs:Date.now()+3_600_000}});
  for(let round=0;round<6&&(round===0||existsSync(marker));round++){await publishOnceV1(b);expect(published().filter(path=>path!=="new.txt")).toEqual([]);await followOnceV1(b);}
  expect(existsSync(marker)).toBe(false);
  await publishOnceV1(b);
  expect([text("q.txt"),text("r.txt"),text("new.txt")]).toEqual(["q\n","r\n","fresh\n"]);
  expect(lost()).toContain("q before\n");
  expect(published()).toEqual(["new.txt"]);
 }finally{await closeReplicaV1(b);}
});

test("a register far behind the fleet head publishes nothing, raises the register-lag finding and resyncs once",async()=>{
 const {tree,store,put,open,marker,published,lost,text:read}=await world();
 const b=await open(),events:string[]=[];
 try{
  const text="same\n",file=join(tmpdir(),`lag-${process.pid}`);
  writeFileSync(file,text);await writeBlobV1(store,"good",sha(text),file);
  const list=Array.from({length:1200},(_,index)=>({version:1 as const,hlc:formatHlcV1({ms:Date.now()-9000,counter:index},"good"),operation:"put" as const,path:`bulk/f${index}.txt`,sha256:sha(text),bytes:text.length,executable:false,base:null}));
  await put("bulk/f0.txt","older\n",-14000,null);list[0]!.base=sha("older\n") as never;
  await appendEventsV1(store,"good",list);
  for(let round=0;round<4;round++)await followOnceV1(b);
  expect(readFileSync(join(tree,"bulk","f7.txt"),"utf8")).toBe(text);
  for(let index=0;index<400;index++){const id=b.book.find(`bulk/f${index}.txt`)!;b.files.clearId(id);b.queue.removeId(id);rmSync(join(tree,"bulk",`f${index}.txt`));}
  writeFileSync(join(tree,"bulk","f0.txt"),"older\n");
  b.dirty=true;
  writeFileSync(join(tree,"new.txt"),"fresh\n");
  const first=await publishOnceV1(b);
  expect(first.published+first.deleted).toBe(0);expect(existsSync(marker)).toBe(true);expect(JSON.parse(readFileSync(marker,"utf8")).reason).toBe("register-lag");
  for(let round=0;round<6&&existsSync(marker);round++){await publishOnceV1(b);expect(published().filter(path=>path!=="new.txt")).toEqual([]);await followOnceV1(b);}
  expect(existsSync(marker)).toBe(false);
  await publishOnceV1(b);
  expect([read("bulk/f0.txt"),read("bulk/f3.txt"),read("new.txt")]).toEqual([text,text,"fresh\n"]);
  expect(lost()).toContain("older\n");
  expect(published()).toEqual(["new.txt"]);
 }finally{await closeReplicaV1(b);}
});

test("never published local-only files written before the marker stay and publish, the stale copy of a file the fleet deleted goes under lost/ and never reaches the journal",async()=>{
 const {tree,store,put,open,mark,marker,published,lost}=await world();
 await put("gone.txt","deleted by the fleet\n",-90_000,null);
 await appendEventsV1(store,"good",[{version:1,hlc:formatHlcV1({ms:Date.now()-70_000,counter:0},"good"),operation:"delete",path:"gone.txt",base:sha("deleted by the fleet\n")}]);
 const b=await open();
 try{
  await put("a.txt","one\n",-9000,null);await followOnceV1(b);
  const past=new Date(Date.now()-60_000),names=Array.from({length:40},(_,index)=>`old${index}.txt`);
  for(const name of names){writeFileSync(join(tree,name),`${name}\n`);utimesSync(join(tree,name),past,past);}
  writeFileSync(join(tree,"gone.txt"),"deleted by the fleet\n");utimesSync(join(tree,"gone.txt"),past,past);
  mark();
  for(let round=0;round<6&&existsSync(marker);round++){await publishOnceV1(b);await followOnceV1(b);}
  expect(existsSync(marker)).toBe(false);
  for(let round=0;round<3;round++){await publishOnceV1(b);await followOnceV1(b);}
  expect(published().sort()).toEqual([...names].sort());
  expect(names.filter(name=>existsSync(join(tree,name))).length).toBe(40);
  expect(existsSync(join(tree,"gone.txt"))).toBe(false);const kept=lost();expect(kept).toContain("deleted by the fleet\n");expect(kept.filter(text=>/^old\d+\.txt\n$/u.test(text))).toEqual([]);
  writeFileSync(join(tree,"after.txt"),"after\n");
  await publishOnceV1(b);
  expect(published().sort()).toEqual([...names,"after.txt"].sort());
 }finally{await closeReplicaV1(b);}
});
```

## Third round: both faults mended (not run yet)
Stage `a-replaced-text-is-known-and-kept-stage` (sum `11dfa844…`, after `rebaseline-tests-know-the-kept-rule-stage`): `journalIdV1` beside `pathJournalsV1`, used at every comparison with journal ids, including a third site (`replica/🟦️.ts` put-base check against the stored head, no test: the blind adopt answers equal content first). Untracked replaced content is kept under `lost/`. Held-out cases are in, plus one plain untracked-old-version case and one for the deleted-path replay check.
Jobs: `replaced-text-joint-CHECK-ONLY-stage-b535d48c-1798734805511` (12 test files), `a-replaced-text-red-CHECK-ONLY-stage-8f39bb5b-1798734806326` (new tests without the repair).
Rust source: compares full ids (`history::stored_shas`) and keeps the copy, so it has neither fault. The installed binary was not inspected.

## Runs of the mend (17:56)
- **Red without the mend:** `a-replaced-text-red-CHECK-ONLY`: exactly the five new cases fail, nothing else.
- **With it:** `replaced-text-joint-CHECK-ONLY` (17f13987…): 9 of 12 files green, `rebaseline.ts` 18 of 18.
- **Old red on live, not ours:** `🕳️blind-journal/🧪️tests/🟦️.test.ts` (21 December) imports `contentRunsV1`; live's module (24 December) has no such export. Nobody else names it. To decide: write the function again or drop the test.
- **Killed by the fence of STOP stages (137):** `🧪️tests/🟦️.ts` after 29 green cases (453 s), `🧪️tests/🩹️heal.ts` after 6. Which path they write to is not known; the land command's test has the same sign and is being traced.
