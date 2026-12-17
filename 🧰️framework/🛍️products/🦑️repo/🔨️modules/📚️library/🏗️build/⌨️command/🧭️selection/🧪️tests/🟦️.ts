import{test,expect}from"bun:test";
import{Database}from"bun:sqlite";
import{tmpdir}from"node:os";
import{defaultBuildRoutesV1,repositoryCommandReadsGraphV1,repositoryCommandKernelV1,repositoryCommandKernelKeyV1,repositoryCommandKindNestsV1,repositoryCommandMemoryCappedV1,repositoryCommandPartitionPlanV1}from"../🟦️.ts";
import operations from "../../../⚙️operations/🔣️catalog.json" with {type:"json"};
import fixture from"./🔣️.json";
import routing from"../🔣️.json";
import routingSchema from"../🧬️schema/🔣️.json";
import Ajv from"ajv";

test("the memory cap of a command process follows the fixture table and an independent SQLite model of the declared kinds and free verbs",()=>{
 const db=new Database(":memory:");
 try{
  for(const row of fixture.cases){
   const kind=repositoryCommandKernelV1(row.args,{}).kind,verb=row.args[0]!,model=db.query("select ((?1 in ('runtime','task','graph-current','graph-pinned') and ?2 not in ('tools','reset','remote-execution','leases','doctor','capacity','fleet','scheduler','test-file','typecheck','land','limits')) or ?1 in ('cache','cache-ledger')) as capped").get(kind,verb)as{capped:number};
   expect(repositoryCommandMemoryCappedV1(row.args,{}),row.args.join(" ")).toBe(row.capped);
   expect(Boolean(model.capped),row.args.join(" ")).toBe(row.capped);
  }
 }finally{db.close();}
});

test("the advertised kernels and current graph refinement preserve child argument boundaries", () => {
 for (const row of operations.operations) {
  const kernel=row.name==="graph"?"graph-current":row.kernel;
  expect(kernel, row.name).toBe(repositoryCommandKernelV1([row.name], {}).kind);
 }
 expect(repositoryCommandKernelV1(["graph","--graph-policy=fresh"], {}).kind).toBe("runtime");
 expect(repositoryCommandKernelV1(["show","projects"], {}).kind).toBe("graph-current");
 expect(repositoryCommandKernelV1(["show","projects","--graph-policy=fresh"], {}).kind).toBe("runtime");
 expect(repositoryCommandKernelV1(["inputs","p","--graph-policy=fresh"], {}).kind).toBe("runtime");
 expect(repositoryCommandKernelV1(["show","project","p"], {}).kind).toBe("runtime");
 expect(repositoryCommandKernelV1(["show","project","p","--graph-policy=current"], {}).kind).toBe("graph-current");
 expect(repositoryCommandKernelV1(["graph"], {SEMIO_BUILD_GRAPH_VERIFY:"1"}).kind).toBe("runtime");
 for (const child of ["--help", "--tasks"]) expect(repositoryCommandKernelV1(["cache", "status", "--", child], {}).kind).toBe("cache-ledger");
 expect(repositoryCommandKernelV1(["cache", "status", "--tasks"], {}).kind).toBe("cache");
});


test("explicit reuse selects the retained reader, which checks the publication coordinates",()=>{
 const db=new Database(":memory:");
 try{
  const predict=db.query(`SELECT CASE WHEN json_extract(?1,'$.SEMIO_BUILD_REUSE_GRAPH')='true'
   AND (?2='graph'
    OR (?2='show' AND (?3 IN ('projects','targets') OR (?3='project' AND ?4<>'' AND ?4 NOT LIKE '-%'))))
   THEN 'graph-pinned' ELSE 'runtime' END AS kind`);
  for(const row of fixture.pinnedQueries){
   const oracle=predict.get(JSON.stringify(row.environment),row.args[0]!,row.args[1]??"",row.args[2]??"") as {kind:string};
   expect(oracle.kind).toBe(row.expected);
   const selected=repositoryCommandKernelV1(row.args,row.environment);
   expect<string>(selected.kind).toBe(row.expected);
   if(selected.kind==="graph-pinned"){
    expect(selected.entry).toEndWith(fixture.pinnedEntry);
    expect(repositoryCommandMemoryCappedV1(row.args,row.environment)).toBe(true);
   }
  }
 }finally{db.close();}
});


test("the public inventory declares the native graph requests selected for each operation",()=>{
 const db=new Database(":memory:");
 try{
  const fixture=require("./native-graph-requests.json");
  const expected=db.query("select value from json_each(?1) where key=?2");
  for(const row of defaultBuildRoutesV1().operations){
   const model=expected.get(JSON.stringify(fixture),row.operation) as {value:string}|null;
   expect(row.nativeGraphRequests,row.operation).toEqual(model?JSON.parse(model.value):[]);
  }
 }finally{db.close();}
});

test("the public inventory exposes the bootstrap each backend requires",()=>{
 const db=new Database(":memory:");
 try{
  const catalog=JSON.stringify(operations.operations);
  const statement=db.query("SELECT json_extract(value,'$.requires') AS fallback,json_extract(value,'$.toolRequirements') AS overrides FROM json_each(?) WHERE json_extract(value,'$.name')=?");
  for(const row of defaultBuildRoutesV1().operations){
   const model=statement.get(catalog,row.operation) as {fallback:string;overrides:string|null};
   expect(row.requires,row.operation).toBe(model.fallback);
   expect(row.toolRequirements,row.operation).toEqual(model.overrides===null?undefined:JSON.parse(model.overrides));
  }
 }finally{db.close();}
});

test("a kernel is keyed by one repository-relative path that the pinning door and the looking-up command share, whatever the working directory of the process",()=>{
 const kernel=repositoryCommandKernelV1(["cache","status"],{}),key=repositoryCommandKernelKeyV1(kernel.entry),root=kernel.entry.slice(0,kernel.entry.length-key.length);
 expect(key.startsWith("..")).toBe(false);expect(key.endsWith("/💾️cache/📋️ledger/🟦️.ts")).toBe(true);expect(root.endsWith("/")).toBe(true);
 const cwd=process.cwd();try{process.chdir(tmpdir());expect(repositoryCommandKernelKeyV1(repositoryCommandKernelV1(["cache","status"],{}).entry)).toBe(key);}finally{process.chdir(cwd);}
 for(const row of fixture.cases)expect(repositoryCommandKernelKeyV1(repositoryCommandKernelV1(row.args,{}).entry).startsWith(".."),row.args.join(" ")).toBe(false);
});

test("doctor is a native runtime verb that needs no dependencies and plans no graph, so the runtime kernel refuses it instead of loading a planned graph",()=>{
 const row=operations.operations.find(row=>row.name==="doctor")!;
 expect([row.kernel,row.requires,row.nativeHandlers]).toEqual(["runtime","none",["doctor::try_run","build_queries::show_fast_build_query"]]);
 for(const args of [["doctor"],["doctor","--only=dependencies"],["doctor","--facts"]])expect(repositoryCommandReadsGraphV1(args,{}),args.join(" ")).toBe(false);
 expect(repositoryCommandReadsGraphV1(["run","repo-task-scope:test"],{})).toBe(true);
});

test("the sealed partition plan matches the declared nesting scope and an independent SQLite scan of fleet controls",()=>{
 const db=new Database(":memory:");
 try{
  const declared={nesting:routingSchema.properties.nesting,nestingCases:routingSchema.properties.nestingCases},ajv=new Ajv();
  expect(ajv.validate({type:"object",required:["nesting","nestingCases"],properties:declared},{nesting:routing.nesting,nestingCases:routing.nestingCases}),JSON.stringify(ajv.errors)).toBe(true);
  const oracle=db.query(`WITH RECURSIVE
   args AS (SELECT key AS position, value AS word FROM json_each(?1)),
   words AS (
    SELECT position, word, instr(word,'=') AS equals,
      CASE WHEN instr(word,'=')>0 THEN substr(word,1,instr(word,'=')-1) ELSE word END AS option
    FROM args
   ),
   walk(position,target) AS (
    SELECT 2,NULL WHERE json_extract(?1,'$[0]')='fleet' AND json_extract(?1,'$[1]')='run'
    UNION ALL
    SELECT walk.position + CASE WHEN words.equals=0 AND words.option IN (SELECT value FROM json_each(?2)) THEN 2 ELSE 1 END,
      CASE WHEN words.option='--on' THEN CASE WHEN words.equals=0 THEN next.word ELSE substr(words.word,words.equals+1) END ELSE walk.target END
    FROM walk JOIN words ON words.position=walk.position LEFT JOIN args AS next ON next.position=walk.position+1
    WHERE words.word<>'--'
   )
   SELECT COALESCE((SELECT target<>'' AND target<>?3 AND substr(target,1,1)<>'-' FROM walk ORDER BY position DESC LIMIT 1),0) AS named`);
  for(const row of routing.nestingCases){
   const kind=repositoryCommandKernelV1(row.args,{}).kind;
   const model=oracle.get(JSON.stringify(row.args),JSON.stringify(routing.nesting.namedFleetRun.options),routing.nesting.namedFleetRun.automaticTarget) as {named:number};
   const plan=repositoryCommandPartitionPlanV1(row.args,{});
   expect(plan.namedFleetRun,row.args.join(" ")).toBe(Boolean(model.named));
   expect(plan.requiresAllKernels,row.args.join(" ")).toBe(row.nests);
   expect(repositoryCommandKindNestsV1(kind)&&!model.named,row.args.join(" ")).toBe(row.nests);
  }
  expect(routing.nesting.kinds).toEqual(["runtime","task","utility"]);
 }finally{db.close();}
});
