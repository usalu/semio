import{expect,test}from"bun:test";
import{fileURLToPath}from"node:url";
import{repositoryCommandKernelKeyV1,repositoryCommandKernelV1,repositoryCommandKindNestsV1}from"../../../⌨️command/🧭️selection/🟦️.ts";
import kernelSchema from"../../../⌨️command/🧭️selection/🧬️schema/🔣️.json"with{type:"json"};
import{acquirePartitionGroupV1,partitionGroupV1,releasePartitionPinV1}from"../../🔀️partition/📌️retention/🟦️.ts";
import{readSealedPointerV1,sealedEntryOfV1}from"../../🟦️.ts";
import{groupWorldV1}from"../../🧪️tests/🧫️fixtures/🧲️group-world.ts";
import{sealedDemandsNewerV1,startImplementationV1}from"../🟦️.ts";
import{Database}from"bun:sqlite";
import cases from"./serve-at-once.json"with{type:"json"};

const argv=["repo","run","project:target"],environment={SEMIO_REPO_SEAL:"sealed",SEMIO_LANGUAGE:"en"};
const door=repositoryCommandKernelKeyV1(fileURLToPath(new URL("../../🚪️entry/🟦️.ts",import.meta.url)));
const kernel=repositoryCommandKernelV1(argv.slice(1),environment),kernels=(kernel&&repositoryCommandKindNestsV1(kernel.kind)?Object.values(kernelSchema.properties.kernels.const).map(path=>repositoryCommandKernelKeyV1(fileURLToPath(new URL("../../../⌨️command/"+path,import.meta.url)))):[repositoryCommandKernelKeyV1(kernel!.entry)]);

const start=async(world:ReturnType<typeof groupWorldV1>,promoted:string[],asked:unknown[],alive:number,words:readonly string[]=argv)=>{
 const prior=process.exitCode,stderr=process.stderr.write.bind(process.stderr),said:string[]=[];
 process.stderr.write=((text:string)=>{said.push(String(text));return true;}) as never;
 try{
  await startImplementationV1(world.root,[...words],environment,{policy:world.policy,refresh:()=>undefined,refreshIdle:()=>false,
   promotionCapacity:async(incoming,_write,signal,work)=>work({...incoming,SEMIO_HOST_CAPACITY_GRANT:"fixture"},signal??new AbortController().signal),
   promote:async(_root,entry,_environment)=>{promoted.push(entry);return{status:"fresh",pointer:readSealedPointerV1(sealedEntryOfV1(world.root,entry,world.policy))!};},
   groupRefresh:(root,entry,list)=>{asked.push({root,entry,list});return alive;}});
 }finally{process.stderr.write=stderr;process.exitCode=prior;}
 return said.join("");
};

test("only an explicit demand for newer source waits for a publication",()=>{
 using db=new Database(":memory:");
 const oracle=db.query(`WITH head AS (SELECT key,value FROM json_each(?1) WHERE key<coalesce((SELECT min(key) FROM json_each(?1) WHERE value='--'),1000)),
  words AS (SELECT value,row_number() OVER (ORDER BY key) AS at FROM head h WHERE value NOT LIKE '-%' AND coalesce((SELECT value FROM head p WHERE p.key=h.key-1),'') NOT IN ('--language','--repo','--tool','--workers','--graph-policy'))
  SELECT ?2 OR ?3 OR ?4 OR EXISTS(SELECT 1 FROM head h WHERE value='--graph-policy=fresh' OR value='fresh' AND (SELECT value FROM head p WHERE p.key=h.key-1)='--graph-policy')
  OR coalesce((SELECT value FROM words WHERE at=CASE WHEN (SELECT value FROM words WHERE at=1)='repo' THEN 2 ELSE 1 END),'') IN ('test','test-file','test-rust') AS newer`);
 for(const row of cases){
  expect(sealedDemandsNewerV1(row.argv,row),row.argv.join(" ")).toBe(row.newer);
  expect(Boolean((oracle.get(JSON.stringify(row.argv),Number(row.current),Number(row.stage),Number(row.restarted)) as{newer:number}).newer),row.argv.join(" ")).toBe(row.newer);
 }
});

/** 🕰️ A store whose sealed group is a day old and whose tree has moved since. */
const aged=(world:ReturnType<typeof groupWorldV1>)=>{
 const held=[door,...kernels].map(name=>world.install(name,"old","same",Date.now()-86_400_000));
 const admission=acquirePartitionGroupV1(world.root,door,kernels,partitionGroupV1(held[0]!,held.slice(1)),world.policy);releasePartitionPinV1(world.root,admission.token,world.policy);
};

test("a command runs the sealed group at once when the tree has moved, and one promoter is asked beside it",async()=>{
 const world=groupWorldV1({},"process.exit(0);"),promoted:string[]=[],asked:unknown[]=[];
 try{
  aged(world);
  const said=await start(world,promoted,asked,process.pid);
  expect(promoted,"nothing waits for a publication").toEqual([]);expect(asked.length).toBe(1);expect(said).toContain("process "+process.pid);
  await start(world,promoted,asked,process.pid);expect(asked.length,"one promoter at a time").toBe(1);
 }finally{world.dispose();}
});

test("a command that demands the newer source promotes before it runs",async()=>{
 const world=groupWorldV1({},"process.exit(0);"),promoted:string[]=[];
 try{aged(world);await start(world,promoted,[],process.pid,[...argv,"--graph-policy=fresh"]);expect(promoted.length).toBeGreaterThan(0);}finally{world.dispose();}
});

test("pointers captured in another checkout do not make this one wait",async()=>{
 const world=groupWorldV1({},"process.exit(0);"),promoted:string[]=[],asked:unknown[]=[];
 try{
  aged(world);
  for(const name of[door,...kernels])world.install(name,"lane","same",Date.now()-86_400_000,world.root+"-lane");
  await start(world,promoted,asked,process.pid);
  expect(promoted).toEqual([]);
 }finally{world.dispose();}
});
