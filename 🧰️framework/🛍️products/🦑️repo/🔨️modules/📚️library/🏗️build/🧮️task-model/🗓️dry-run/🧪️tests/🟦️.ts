import Ajv from "ajv";
import {Database} from "bun:sqlite";
import {expect, spyOn, test} from "bun:test";
import {buildDryRunPlanV1, planBuildTasksV1, type BuildTaskRequestV1} from "../../🟦️.ts";
import {readBuildGraphV1} from "../../../🕸️graph/📜️contract/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./🔣️.json" with {type:"json"};
import affectedArguments from "../../../🧭️selection/🏃️run-many/🧪️tests/affected.json" with {type:"json"};
import affectedFixture from "../🎯️affected/🧪️tests/🔣️.json" with {type:"json"};
import workerSchema from "../../../🕸️graph/🔍️projection/📡️worker/🔣️.json" with {type:"json"};

const accepts = new Ajv().compile(schema);
const graph = readBuildGraphV1(fixture.graph);
const nonempty = (edges: Readonly<Record<string, readonly string[]>>) => Object.fromEntries(Object.entries(edges).filter(([, dependencies]) => dependencies.length));
const affectedOptions = (row:(typeof fixture.affected)[number]) => [
  "affected",`--targets=${row.targets.join(",")}`,
  ...("all" in row?["--all"]:[`--files=${row.files.join(",")}`]),
  ...("exclude" in row?[`--exclude=${row.exclude!.join(",")}`]:[]),
];

test("the existing semio planner agrees with the shared dry-run cases", () => {
  for (const row of fixture.cases) {
    const request = row.request as BuildTaskRequestV1;
    if (row.error) {
      expect(() => planBuildTasksV1(graph, request)).toThrow(row.error);
      continue;
    }
    const plan = buildDryRunPlanV1(planBuildTasksV1(graph, request));
    expect(accepts(plan)).toBe(true);
    expect(plan.selected).toEqual(row.selected!);
    expect(plan.tasks.roots).toEqual(row.roots!);
    expect(nonempty(plan.tasks.dependencies)).toEqual(row.edges as Record<string,readonly string[]>);
    expect(nonempty(plan.tasks.continuousDependencies ?? {})).toEqual(row.continuous as Record<string,readonly string[]>);
  }
});

test("the TypeScript affected selection and Bun glob agree with the shared build plans", async () => {
  const {affectedBuildProjectsV1, selectBuildTasksV1} = await import("../../../🧭️selection/🟦️.ts");
  const {createScriptProcessEnvelope,withScriptProcessEnvelope} = await import("../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts");
  await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"test:affected-dry-run",maximumElapsedMilliseconds:10000},{},Date.now()), async original => {
    for (const row of fixture.affected) {
      if (row.projects) expect(affectedBuildProjectsV1(graph,row.files)).toEqual(row.projects);
      const request=await selectBuildTasksV1(process.cwd(),graph,affectedOptions(row),original);
      if ("error" in row) {
        expect(()=>planBuildTasksV1(graph,request)).toThrow(row.error!);
        continue;
      }
      const actual=buildDryRunPlanV1(request.tasks.length?planBuildTasksV1(graph,request):{version:1,tasks:{},selected:[]});
      expect(accepts(actual)).toBe(true);
      expect(actual.selected).toEqual(row.selected);
    }
  });
});

test("SQLite independently closes the deepest changed-file owner over reverse project edges", () => {
  const row=fixture.affected.find(entry=>entry.files[0]==="packages/lib/ä.ts")!;
  const db=new Database(":memory:");
  try {
    const result=db.query(`WITH RECURSIVE projects(name,root) AS (
      SELECT key,json_extract(value,'$.root') FROM json_each(?1,'$.projects')
    ), initial(name) AS (
      SELECT name FROM projects WHERE root='.' OR instr(?2,root||'/')=1 ORDER BY length(root) DESC,name LIMIT 1
    ), edges(owner,dependency) AS (
      SELECT json_extract(value,'$.source'),json_extract(value,'$.target') FROM json_each(?1,'$.dependencies')
    ), affected(name) AS (
      SELECT name FROM initial UNION SELECT owner FROM edges JOIN affected ON edges.dependency=affected.name JOIN projects ON projects.name=edges.owner
    ) SELECT name FROM affected ORDER BY name`).all(JSON.stringify(fixture.graph),row.files[0]!) as {name:string}[];
    expect(result.map(item=>item.name)).toEqual(row.projects!);
  } finally {db.close();}
});

test("SQLite selects the deepest root and resolves equal roots by project name", () => {
  const {projects,rows}=affectedFixture.ownerTies,db=new Database(":memory:");
  try{
    const owner=db.query(`SELECT key AS name FROM json_each(?1) WHERE json_extract(value,'$.root')='.'
      OR instr(?2,json_extract(value,'$.root')||'/')=1 ORDER BY length(json_extract(value,'$.root')) DESC,key LIMIT 1`);
    for(const row of rows)expect((owner.all(JSON.stringify(projects),row.path) as {name:string}[]).map(item=>item.name)).toEqual(row.projects);
  }finally{db.close();}
});

test("Ajv independently verifies the closed affected worker request",()=>{
  const validate=new Ajv({strict:false}).compile(workerSchema),wire=affectedFixture.wire;
  expect(validate(wire.valid)).toBe(true);
  for(const row of wire.invalid)expect(validate(row),JSON.stringify(row)).toBe(false);
});

test("SQLite independently closes explicit task edges into the same plan", () => {
  const row = fixture.cases.find(entry=>entry.request.tasks.join() === "other:check")!;
  const selected = row.request.tasks[0]!;
  const db = new Database(":memory:");
  try {
    const nodes = db.query(`WITH RECURSIVE available(id,project,target,definition) AS (
      SELECT p.key||':'||t.key,p.key,t.key,t.value FROM json_each(?1,'$.projects') p, json_each(p.value,'$.targets') t
    ), edges(owner,dependency) AS (
      SELECT a.id, child.id FROM available a, json_each(a.definition,'$.dependsOn') d JOIN available child ON child.id=CASE WHEN d.type='object' THEN json_extract(d.value,'$.target') ELSE d.value END
    ), closure(id) AS (VALUES(?2) UNION SELECT dependency FROM edges JOIN closure ON closure.id=owner)
    SELECT a.id,a.project,a.target,e.dependency AS dependency,coalesce(json_extract(b.definition,'$.continuous'),0) AS continuous
    FROM closure c JOIN available a ON a.id=c.id LEFT JOIN edges e ON e.owner=a.id LEFT JOIN available b ON b.id=e.dependency`).all(JSON.stringify(fixture.graph),selected) as {id:string;project:string;target:string;dependency:string|null;continuous:number}[];
    const tasks = Object.fromEntries(nodes.map(({id,project,target})=>[id,{id,target:{project,target}}]));
    const edges = (continuous:number) => Object.fromEntries(Object.keys(tasks).map(id=>[id,nodes.flatMap(row=>row.id===id&&row.dependency!==null&&row.continuous===continuous?[row.dependency]:[]).sort()]));
    const dependencies = edges(0), continuousDependencies = edges(1), roots = Object.keys(tasks).filter(id=>!dependencies[id]!.length&&!continuousDependencies[id]!.length);
    expect(buildDryRunPlanV1(planBuildTasksV1(graph,{tasks:[selected]}))).toEqual({tasks:{tasks,dependencies,continuousDependencies,roots},selected:[selected]});
  } finally { db.close(); }
});

const executable = process.env.SEMIO_TEST_GRAPH_WORKER;

test("SQLite independently resolves ordered run-many name, directory and tag selection",()=>{
  const db=new Database(":memory:");
  try{
    const select=db.query(`WITH projects AS (SELECT key AS name,value FROM json_each(?1,'$.projects')),
      patterns AS (SELECT key AS position,value,
        ltrim(value,'!') AS pattern,substr(value,1,1)='!' AS negative FROM json_each(?2,'$.projects')),
      selectors AS (SELECT * FROM patterns UNION ALL SELECT -1,value,value,1 FROM json_each(?2,'$.exclude')),
      matches AS (SELECT name,position,negative FROM projects CROSS JOIN selectors WHERE CASE
        WHEN pattern LIKE 'name:%' THEN name GLOB substr(pattern,6)
        WHEN pattern LIKE 'directory:%' THEN json_extract(projects.value,'$.root') GLOB substr(pattern,11)
        WHEN pattern LIKE 'tag:%' THEN EXISTS (SELECT 1 FROM json_each(projects.value,'$.tags') WHERE value GLOB substr(pattern,5))
        ELSE name GLOB pattern OR json_extract(projects.value,'$.root') GLOB pattern END),
      selected AS (SELECT * FROM projects WHERE NOT EXISTS (SELECT 1 FROM matches WHERE matches.name=projects.name AND position=-1)
        AND coalesce((SELECT NOT negative FROM matches WHERE matches.name=projects.name AND position>=0 ORDER BY position DESC LIMIT 1),
          (SELECT negative FROM patterns ORDER BY position LIMIT 1),true))
      SELECT name||':'||target.key||coalesce(':'||coalesce(?3,CASE WHEN json_type(target.value,'$.configurations.'||?4) IS NOT NULL THEN ?4 END),'') AS id
      FROM selected,json_each(selected.value,'$.targets') AS target WHERE EXISTS (SELECT 1 FROM json_each(?2,'$.targets') AS pattern WHERE target.key GLOB pattern.value)
      ORDER BY name,target.key`);
    for(const row of fixture.runManyExecution){
      if("error" in row)continue;
      const {selection,configuration}=row.request,{mode}=selection;
      const tasks=select.all(JSON.stringify(fixture.graph),JSON.stringify(selection),configuration??null,mode??null) as {id:string}[];
      expect(tasks.map(({id})=>id)).toEqual(row.selected);
    }
  }finally{db.close();}
});

test.skipIf(!executable)("the issued run-many worker preserves selection, diagnostics and the literal argv tail",async()=>{
  const {selectBuildTasksV1}=await import("../../../🧭️selection/🟦️.ts");
  const {nativeRunManySelectionV1,nativeTaskPlanV1}=await import("../../../🕸️graph/🔍️projection/📡️worker/🟦️.ts");
  const {createIssuedResourceControlV1,createScriptProcessEnvelope,withScriptProcessEnvelope}=await import("../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts");
  const validate=new Ajv({strict:false}).compile(workerSchema),version=1,operation="task-selection";
  const projects=Object.fromEntries(Object.entries(graph.projects).map(([name,{root,tags,targets}])=>[name,{root,tags,targets:Object.fromEntries(Object.keys(targets).map(target=>[target,{}]))}]));
  const keys=workerSchema.definitions.Worker.const,sites=[keys.environment,keys.taskSelectionEnvironment,"SEMIO_TOOL_REPO","SEMIO_BUILD_MODE"],saved=sites.map(name=>process.env[name]);
  process.env[keys.environment]="1";process.env[keys.taskSelectionEnvironment]="1";process.env.SEMIO_TOOL_REPO=executable!;
  try{
    await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"test:run-many-selection",maximumElapsedMilliseconds:10000},{},Date.now()),async original=>{
      const phase=createIssuedResourceControlV1(original,"test:run-many-selection",9000);
      for(const row of fixture.runManyExecution){
        process.env.SEMIO_BUILD_MODE=row.request.selection.mode;
        const request={...row.request,selection:{...row.request.selection,operation:"run-many" as const}};
        const wire={version,operation,graph:{version,projects},request};
        expect(validate(wire),JSON.stringify(validate.errors)).toBe(true);
        const {selection}=request;
        expect(validate({...wire,request:{...request,selection:{...selection,argv:row.argv}}})).toBe(false);
        const selected=await nativeRunManySelectionV1(process.cwd(),graph,request,original,phase);
        const run=()=>selectBuildTasksV1(process.cwd(),graph,row.argv,original,undefined,undefined,phase);
        if("error" in row){expect(selected).toBeUndefined();await expect(run()).rejects.toThrow(row.error);continue;}
        const result=await run(),reference=await selectBuildTasksV1(process.cwd(),graph,row.argv,original);
        expect(selected).toEqual(row.selected);
        expect(result).toEqual(reference);
        expect(result.tasks).toEqual(row.selected);
        expect(result.args).toEqual(row.forwarded);
      }
      const {createTestScratchDirectoryV1}=await import("../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🎛️execution/🟦️.ts"),
        {semioLocalExecutorV1}=await import("../../../🔧️tools/🐙️semio/🚀️exec/🟦️.ts"),{SemioStoreV1}=await import("../../../🔧️tools/🐙️semio/🗄️store/🟦️.ts"),
        {runPlannedSemioTasksV1}=await import("../../../🔧️tools/🐙️semio/🏁️scheduler/🟦️.ts"),{join}=await import("node:path"),{rm,writeFile}=await import("node:fs/promises");
      const workspace=createTestScratchDirectoryV1("run-many-dispatch"),body=join(workspace,"body.mjs"),row=fixture.runManyDispatch,isolated=structuredClone(graph);
      try{
        await writeFile(body,"console.log(JSON.stringify(process.argv.slice(2)));\n");
        for(const identity of row.selected){
          const [name,target]=identity.split(":");
          Object.assign(isolated.projects[name!]!.targets[target!]!,{execution:{kind:"command",program:process.execPath,args:[body,identity]},cache:false});
        }
        const request=await selectBuildTasksV1(process.cwd(),isolated,row.argv,original,undefined,undefined,phase);
        const plan=await nativeTaskPlanV1(process.cwd(),isolated,request,original,phase);
        expect(request.tasks).toEqual(row.selected);
        expect(plan?.selected).toEqual(row.selected);
        const output:string[]=[],events:string[][]=[];
        const ports={
          workspace,store:new SemioStoreV1(join(workspace,"store")),inventory:async()=>[],environment:{},now:Date.now,
          execute:semioLocalExecutorV1(workspace,()=>({...process.env})),write:(chunk:string)=>{output.push(chunk);},
        };
        const receipt=await runPlannedSemioTasksV1(isolated,request,plan!,ports,{
          signal:phase.signal,onEvent:event=>{if(event.kind==="start"||event.kind==="end")events.push([event.kind,event.task]);},
        });
        expect(receipt.exitCode).toBe(0);
        expect(receipt.tasks.map(({status})=>status)).toEqual(["executed","executed"]);
        expect(output.join("").trim().split("\n").map(line=>JSON.parse(line))).toEqual(row.observed);
        expect(events).toEqual(row.events);
        const stopped=new AbortController();
        output.length=0;
        const cancelled=await runPlannedSemioTasksV1(isolated,request,plan!,ports,{
          signal:AbortSignal.any([phase.signal,stopped.signal]),
          onEvent:event=>{if(event.kind==="end"&&event.task===row.cancelAfter)stopped.abort();},
        });
        expect(cancelled.cancelled).toBe(true);
        expect(cancelled.tasks.map(({id,status})=>[id,status])).toEqual(row.cancelled);
        expect(JSON.parse(output.join("").trim())).toEqual(row.observed[0]);
      }finally{await rm(workspace,{recursive:true,force:true});}
    });
  }finally{sites.forEach((name,index)=>{process.env[name]=saved[index];});}
});
test.skipIf(!executable)("the admitted affected worker serves the shared project corpus and a large dependent closure",async()=>{
  const {createIssuedResourceControlV1,createScriptProcessEnvelope,withScriptProcessEnvelope}=await import("../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts");
  const {nativeAffectedProjectsV1}=await import("../../../🕸️graph/🔍️projection/📡️worker/🟦️.ts");
  const {affectedBuildProjectsV1}=await import("../../../🧭️selection/🟦️.ts");
  const {backend}=await import("../../../🔧️tools/🐙️semio/🔌️backend/🟦️.ts");
  const response=new Ajv({strict:false}).compile({$ref:"#/definitions/AffectedProjectsResult",definitions:workerSchema.definitions});
  const previous={SEMIO_ADMITTED_GRAPH_WORKER:process.env.SEMIO_ADMITTED_GRAPH_WORKER,SEMIO_TOOL_REPO:process.env.SEMIO_TOOL_REPO};
  process.env.SEMIO_ADMITTED_GRAPH_WORKER="1";process.env.SEMIO_TOOL_REPO=executable!;
  try{
    await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"test:affected-projects",maximumElapsedMilliseconds:10000},{},Date.now()),async original=>{
      const phase=createIssuedResourceControlV1(original,"test:affected-projects",9000);
      for(const row of fixture.affected){
        if(!("projects" in row))continue;
        const projects=await nativeAffectedProjectsV1(process.cwd(),graph,row.files,original,phase);
        expect(response({version:1,projects})).toBe(true);
        expect(projects).toEqual(affectedBuildProjectsV1(graph,row.files));
        expect(projects).toEqual(row.projects);
      }
      for(const row of affectedFixture.globPatterns){
        const shared=structuredClone(graph);
        shared.namedInputs={...shared.namedInputs,shared:[`{workspaceRoot}/${row.pattern}`]};
        expect(new Bun.Glob(row.pattern).match(row.path)).toBe(row.matched);
        expect(await nativeAffectedProjectsV1(process.cwd(),shared,[row.path],original,phase)).toEqual(row.matched?["other"]:[]);
      }
      const unsupported=structuredClone(graph);
      unsupported.namedInputs={...unsupported.namedInputs,shared:["{workspaceRoot}/shared/{a,{b,c}}.ts"]};
      const files=["shared/a.ts"];
      expect(await nativeAffectedProjectsV1(process.cwd(),unsupported,files,original,phase)).toBeUndefined();
      expect(affectedBuildProjectsV1(unsupported,files)).toEqual(["other"]);

      const actualFiles=fixture.affected[0]!.files;
      const context={root:process.cwd(),graph,invocation:original,phase,tool:"semio",workers:"off",release:async()=>undefined,
        args:["affected","--targets=unpublished",`--files=${actualFiles.join(",")}`]} as const;
      expect(await backend.affectedProjects!(context,actualFiles)).toEqual(["app","bridge","lib"]);
      const output=spyOn(console,"log").mockImplementation(()=>undefined);
      try{
        await backend.execute(context);
        expect(output.mock.calls).toEqual([["[semio] no affected tasks"]]);
      }finally{output.mockRestore();}

      const large=affectedFixture.large,names=Array.from({length:large.projects},(_,at)=>String(at));
      const projects=Object.fromEntries(names.map(name=>[name,{name,root:`owned/${name}`,targets:{test:{inputs:["shared"],execution:{kind:"noop"}}}}]));
      const dependencies=names.slice(0,-1).map((source,at)=>({source,target:names[at+1]!}));
      const workload=readBuildGraphV1({version:1,projects,dependencies,namedInputs:{shared:[large.workspaceInput]}});
      const paths=[large.trigger,...Array.from({length:large.unownedFiles},(_,at)=>`outside/${at}.txt`)],at=performance.now();
      const actual=await nativeAffectedProjectsV1(process.cwd(),workload,paths,original,phase);
      expect(actual).toEqual(names.toSorted());
      console.error("Native affected closure",JSON.stringify({projects:large.projects,edges:dependencies.length,files:paths.length,ms:performance.now()-at}));
    });
  }finally{
    for(const [key,value] of Object.entries(previous)){if(value===undefined)delete process.env[key];else process.env[key]=value;}
  }
},15000);

test.skipIf(!executable)("owned native worker selects and plans against the original graph and phase", async () => {
  const {createIssuedResourceControlV1,createScriptProcessEnvelope,withScriptProcessEnvelope} = await import("../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts");
  const {selectBuildTasksV1} = await import("../../../🧭️selection/🟦️.ts");
  const {nativeDryRunV1} = await import("../../../🕸️graph/🔍️projection/📡️worker/🟦️.ts");
  const {backend} = await import("../../../🔧️tools/🐙️semio/🔌️backend/🟦️.ts");
  const marker = process.env.SEMIO_ADMITTED_GRAPH_WORKER, repo = process.env.SEMIO_TOOL_REPO;
  const env = (key:string,value:string|undefined) => {if(value===undefined)delete process.env[key];else process.env[key]=value;};
  try {
    process.env.SEMIO_ADMITTED_GRAPH_WORKER = "1";
    process.env.SEMIO_TOOL_REPO = executable!;
    const invocation = (buildMode?:string)=>createScriptProcessEnvelope({version:1,owner:"test:admitted-dry-run",maximumElapsedMilliseconds:10000},{...buildMode===undefined?{}:{buildMode}},Date.now());
    for (const row of fixture.selections) {
      await withScriptProcessEnvelope(invocation(row.request.authority), async original => {
        const request = await selectBuildTasksV1(process.cwd(),graph,row.argv,original);
        const expected = buildDryRunPlanV1(planBuildTasksV1(graph,{...request,authority:row.request.authority as "release"|undefined}));
        const phase = createIssuedResourceControlV1(original,"test:build-dry-run",5000);
        const actual = await nativeDryRunV1(process.cwd(),graph,row.request,original,phase);
        expect(accepts(actual)).toBe(true);
        expect(actual).toEqual(expected);
        const output = spyOn(console,"log").mockImplementation(()=>undefined);
        try {
          await backend.execute({root:process.cwd(),graph,invocation:original,phase,tool:"semio",workers:"off",args:[...row.argv,"--parallel=2","--dry-run"],release:async()=>undefined});
          expect(output.mock.calls).toHaveLength(1);
          expect(JSON.parse(output.mock.calls[0]![0] as string)).toEqual(expected);
        } finally { output.mockRestore(); }
      });
    }
    await withScriptProcessEnvelope(invocation(), async original => {
      const {default:transport}=await import("../../../🕸️graph/🔍️projection/📡️worker/🔣️.json");
      const {owner,target}=fixture.largeInertGraph,{maximumBytes}=transport.definitions.Worker.const,large=structuredClone(graph);
      large.projects[owner]!.targets[target]!.outputs=["x".repeat(maximumBytes)];
      const row=fixture.selections[0]!,request=await selectBuildTasksV1(process.cwd(),graph,row.argv,original);
      expect(Buffer.byteLength(JSON.stringify(large))).toBeGreaterThan(maximumBytes);
      const actual=await nativeDryRunV1(process.cwd(),large,row.request,original,createIssuedResourceControlV1(original,"test:build-dry-run",5000));
      expect(JSON.stringify(actual)).toBe(JSON.stringify(buildDryRunPlanV1(planBuildTasksV1(graph,request))));
    });
    for(const row of affectedArguments.accepted){
      await withScriptProcessEnvelope(invocation(),async original=>{
        const argv=["affected",...row.argv],expected=await selectBuildTasksV1(process.cwd(),graph,argv,original,undefined,async()=>row.observedFiles??row.files);
        const plan=buildDryRunPlanV1(expected.tasks.length?planBuildTasksV1(graph,expected):{version:1,tasks:{},selected:[]});
        const selection={operation:"affected-argv",argv:row.argv,...(row.observedFiles?{observedFiles:row.observedFiles}:{})};
        const actual=await nativeDryRunV1(process.cwd(),graph,{selection,args:[],excludeDependencies:false},original,createIssuedResourceControlV1(original,"test:affected-argv",5000));
        expect(accepts(actual)).toBe(true);
        expect(actual).toEqual(plan);
      });
    }
    for (const row of fixture.affected) {
      await withScriptProcessEnvelope(invocation(), async original => {
        const request=await selectBuildTasksV1(process.cwd(),graph,affectedOptions(row),original);
        const selection={operation:"affected",files:row.files,all:"all" in row,targets:row.targets,exclude:"exclude" in row?row.exclude:[]};
        const phase=createIssuedResourceControlV1(original,"test:affected-dry-run",5000);
        const actual=await nativeDryRunV1(process.cwd(),graph,{selection,args:[],excludeDependencies:false},original,phase);
        if ("error" in row) {
          expect(actual).toBeInstanceOf(Error);
          expect((actual as Error).message).toBe(row.error!);
          expect(()=>planBuildTasksV1(graph,request)).toThrow(row.error!);
          return;
        }
        const expected=buildDryRunPlanV1(request.tasks.length?planBuildTasksV1(graph,request):{version:1,tasks:{},selected:[]});
        expect(accepts(actual)).toBe(true);
        expect(JSON.stringify(actual)).toBe(JSON.stringify(expected));
      });
    }
    await withScriptProcessEnvelope(invocation(), async original => {
      const empty = {selection:{operation:"run-many",projects:[],exclude:[],targets:["unknown"]},args:[],excludeDependencies:false};
      expect(await nativeDryRunV1(process.cwd(),graph,empty,original,createIssuedResourceControlV1(original,"test:build-dry-run",5000))).toBeUndefined();
      delete process.env.SEMIO_ADMITTED_GRAPH_WORKER;
      expect(await nativeDryRunV1(process.cwd(),graph,fixture.selections[0]!.request,original,createIssuedResourceControlV1(original,"test:build-dry-run",5000))).toBeUndefined();
    });
  } finally {
    env("SEMIO_ADMITTED_GRAPH_WORKER",marker);
    env("SEMIO_TOOL_REPO",repo);
  }
},15000);

test.skipIf(!executable)("issued dry-run refusals preserve public diagnostics, priority and output",async()=>{
  const {createIssuedResourceControlV1,createScriptProcessEnvelope,withScriptProcessEnvelope}=await import("../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts");
  const {isRepoErrorV1,renderRepoErrorV1,repoErrorDataV1,repoErrorExitCodeV1}=await import("../../../../../../../../🔨️modules/🏃️process/🏗️build/🗣️language/🚨️error/🟦️.ts");
  const {nativeDryRunV1}=await import("../../../🕸️graph/🔍️projection/📡️worker/🟦️.ts");
  const {backend}=await import("../../../🔧️tools/🐙️semio/🔌️backend/🟦️.ts");
  const {argument,unavailable}=workerSchema.definitions.Worker.const;
  const ajv=new Ajv({strict:false});
  const requestSchema=ajv.compile(workerSchema),responseSchema=ajv.compile({$ref:"#/definitions/DryRunRefusalResult",definitions:workerSchema.definitions});
  const previous={SEMIO_ADMITTED_GRAPH_WORKER:process.env.SEMIO_ADMITTED_GRAPH_WORKER,SEMIO_TOOL_REPO:process.env.SEMIO_TOOL_REPO};
  const describe=(error:unknown)=>{
    expect(error).toBeInstanceOf(Error);
    if(isRepoErrorV1(error))return {status:repoErrorExitCodeV1(error.code),data:repoErrorDataV1(error),messages:["en","de"].map(language=>renderRepoErrorV1(error,language))};
    return {status:1,message:(error as Error).message};
  };
  try{
    process.env.SEMIO_TOOL_REPO=executable!;
    await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"test:dry-run-refusals",maximumElapsedMilliseconds:15000},{},Date.now()),async original=>{
      const phase=createIssuedResourceControlV1(original,"test:build-dry-run-refusals",12000);
      for(const row of fixture.terminalRefusals){
        const [project,target]=row.task.split(":") as [string,string],selected=structuredClone(graph);
        if("override" in row)Object.assign(selected.projects[project]!.targets[target]!,row.override);
        const request={selection:{operation:"run",task:row.task},args:row.args,excludeDependencies:false};
        const projectOrder=Object.keys(selected.projects),targetOrder=[...new Set(Object.values(selected.projects).flatMap(({targets})=>Object.keys(targets)))];
        const wire={version:1,operation:"dry-run",graph:selected,request:{...request,projectOrder,targetOrder}};
        expect(requestSchema(wire),row.id).toBe(true);
        const worker=Bun.spawn([executable!,argument],{stdin:Buffer.from(JSON.stringify(wire)),stdout:"pipe",stderr:"pipe"});
        const [status,output,errors]=await Promise.all([worker.exited,new Response(worker.stdout).text(),new Response(worker.stderr).text()]);
        expect(errors,row.id).toBe("");
        if("refusal" in row){
          expect(status,row.id).toBe(0);
          const answer=JSON.parse(output);
          expect(responseSchema(answer),row.id).toBe(true);
          expect(answer,row.id).toEqual({version:1,refusal:row.refusal});
          for(const bad of [{...answer,plan:{}},{...answer,refusal:{...answer.refusal,detail:"forged"}},{...answer,refusal:{...answer.refusal,kind:"unknown"}}])expect(responseSchema(bad)).toBe(false);
        }else{
          expect(status,row.id).toBe(unavailable);
          expect(output,row.id).toBe("");
        }
        const args=["run",row.task,"--dry-run",...(row.args.length?["--",...row.args]:[])];
        const run=async(native:boolean,words:string[]=args)=>{
          process.env.SEMIO_ADMITTED_GRAPH_WORKER=native?"1":"0";
          let reads=0;
          const observed={...selected,projects:new Proxy(selected.projects,{ownKeys(target){reads++;return Reflect.ownKeys(target);}})};
          const output=spyOn(console,"log").mockImplementation(()=>undefined);
          try{
            const error=await backend.execute({root:process.cwd(),graph:observed,invocation:original,phase,tool:"semio",workers:"off",args:words,release:async()=>undefined}).then(()=>undefined,error=>error);
            expect(output.mock.calls,row.id).toEqual([]);
            return {reads,diagnostic:describe(error)};
          }finally{output.mockRestore();}
        };
        const retained=await run(false),native=await run(true);
        expect(native.diagnostic,row.id).toEqual(retained.diagnostic);
        if("refusal" in row){
          expect(native.reads,row.id).toBeLessThan(retained.reads);
          expect(describe(await nativeDryRunV1(process.cwd(),selected,request,original,phase))).toEqual(retained.diagnostic);
        }else{
          expect(await nativeDryRunV1(process.cwd(),selected,request,original,phase)).toBeUndefined();
          expect(retained.diagnostic).toEqual({status:1,message:row.retained});
        }
        if(row.id==="explicit-arguments"){
          const invalid=[...args.slice(0,3),"--parallel=0",...args.slice(3)];
          const expected={status:1,message:"Build parallelism must be a positive integer"};
          expect((await run(false,invalid)).diagnostic).toEqual(expected);
          expect((await run(true,invalid)).diagnostic).toEqual(expected);
        }
      }
    });
  }finally{
    for(const [key,value] of Object.entries(previous)){if(value===undefined)delete process.env[key];else process.env[key]=value;}
  }
},15000);

test.skipIf(!executable)("delegated tasks derive their reachable IDs from the issued selection",async()=>{
 const {createIssuedResourceControlV1,createScriptProcessEnvelope,withScriptProcessEnvelope}=await import("../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts");
 const {semioOriginalReachableTasksV1}=await import("../../../🔧️tools/🐙️semio/🔌️backend/🟦️.ts");
 const {default:cases}=await import("./original-selection.json");
 const {repoProfileV1,resetRepoProfileV1}=await import("../../../⏱️profile/🟨️.mjs");
 const names=["SEMIO_ADMITTED_GRAPH_WORKER","SEMIO_TOOL_REPO","SEMIO_REPO_PROFILE"];
 const prior=names.map(name=>process.env[name]);
 try{
  process.env.SEMIO_TOOL_REPO=executable!;
  process.env.SEMIO_REPO_PROFILE="json";
  resetRepoProfileV1();
  for(const enabled of ["0","1"]){
   process.env.SEMIO_ADMITTED_GRAPH_WORKER=enabled;
   const served=()=>repoProfileV1().summary().rows.filter((row:{phase:string})=>row.phase==="orchestration.native-reachability").length;
   const before=served();
   for(const row of cases){
    const original=createScriptProcessEnvelope({version:1,owner:"test:original-plan",maximumElapsedMilliseconds:10000},{tool:row.tool,selection:row.selection},Date.now());
    await withScriptProcessEnvelope(original,async invocation=>{
     const phase=createIssuedResourceControlV1(invocation,"test:original-plan",9000);
     const answer=semioOriginalReachableTasksV1(process.cwd(),graph,invocation,phase);
     if(row.refusal){await expect(answer).rejects.toThrow(row.refusal);return;}
     const ids=await answer;
     for(const id of row.present??[])expect(ids.has(id)).toBe(true);
     for(const id of row.absent??[])expect(ids.has(id)).toBe(false);
    });
   }
   expect(served()-before).toBe(enabled==="1"?2:0);
  }
 }finally{
  resetRepoProfileV1();
  for(const [index,name] of names.entries()){
   if(prior[index]===undefined)delete process.env[name];else process.env[name]=prior[index];
  }
 }
});

test.skipIf(!executable)("owned execution planning preserves the neutral task and argument closure",async()=>{
  const {createIssuedResourceControlV1,createScriptProcessEnvelope,withScriptProcessEnvelope}=await import("../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts");
  const {nativeTaskPlanV1}=await import("../../../🕸️graph/🔍️projection/📡️worker/🟦️.ts");
  const worker=workerSchema.definitions.Worker.const,ajv=new Ajv({strict:false});
  const validateRequest=ajv.compile(workerSchema),validateResponse=ajv.compile({$ref:"#/definitions/TaskPlanResult",definitions:workerSchema.definitions});
  const previous={SEMIO_ADMITTED_GRAPH_WORKER:process.env.SEMIO_ADMITTED_GRAPH_WORKER,SEMIO_TOOL_REPO:process.env.SEMIO_TOOL_REPO};
  process.env.SEMIO_ADMITTED_GRAPH_WORKER="1";process.env.SEMIO_TOOL_REPO=executable!;
  try{
    await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"test:admitted-task-plan",maximumElapsedMilliseconds:15000},{},Date.now()),async original=>{
      const phase=createIssuedResourceControlV1(original,"test:build-task-plan",12000);
      const {namedInputs:_namedInputs,...roster}=fixture.graph;
      const projectOrder=Object.keys(roster.projects),targetOrder=[...new Set(Object.values(roster.projects).flatMap(project=>Object.keys(project.targets)))];
      const wire={version:1,operation:"task-plan",graph:roster,request:{projectOrder,targetOrder,tasks:["other:check"],args:["--literal"],excludeDependencies:false}};
      const run=async(request:unknown)=>{
        const child=Bun.spawn([executable!,worker.argument],{stdin:Buffer.from(typeof request==="string"?request:JSON.stringify(request)),stdout:"pipe",stderr:"pipe"});
        const [status,output,errors]=await Promise.all([child.exited,new Response(child.stdout).text(),new Response(child.stderr).text()]);
        expect(errors).toBe("");
        return {status,output};
      };
      expect(validateRequest(wire)).toBe(true);
      const raw=await run(wire);
      expect(raw.status).toBe(0);
      const document=JSON.parse(raw.output);
      expect(validateResponse(document),JSON.stringify(validateResponse.errors)).toBe(true);
      expect(document.plan.tasks.filter((row:{arguments:boolean})=>row.arguments).map((row:{id:string})=>row.id)).toEqual(["lib:compile","other:check"]);
      for(const row of [{...wire,version:2},{...wire,request:{...wire.request,authority:null}},{...wire,request:{...wire.request,extra:true}},{...wire,graph:{...wire.graph,dependencies:[{source:"app",target:"lib",extra:true}]}}]){
        expect(validateRequest(row)).toBe(false);
        expect(await run(row)).toEqual({status:2,output:""});
      }
      expect(await run(`{"operation":"task-plan",${JSON.stringify(wire).slice(1)}`)).toEqual({status:2,output:""});
      expect(await run(" ".repeat(worker.maximumBytes+1))).toEqual({status:worker.unavailable,output:""});
      for(const row of fixture.execution){
        const request=row.request as BuildTaskRequestV1,actual=await nativeTaskPlanV1(process.cwd(),graph,request,original,phase);
        if("error" in row){
          expect(actual).toBeUndefined();
          expect(()=>planBuildTasksV1(graph,request)).toThrow(row.error!);
        }else{
          expect(actual).toEqual(planBuildTasksV1(graph,request));
          expect(Object.values(actual!.tasks).filter(task=>task.args.length).map(task=>task.id).sort()).toEqual(row.arguments);
        }
      }
      const names=Array.from({length:fixture.executionScale.projects},(_,index)=>`project-${index}`);
      const target={execution:{kind:"noop"}},projects=Object.fromEntries(names.map(name=>[name,{name,root:name,targets:{prepare:target,run:{...target,dependsOn:["prepare"]}}}]));
      const workload=readBuildGraphV1({version:1,projects,dependencies:[]}),request={tasks:names.map(name=>name+":run")};
      const startNative=performance.now(),native=await nativeTaskPlanV1(process.cwd(),workload,request,original,phase),nativeMs=performance.now()-startNative;
      const startRetained=performance.now(),retained=planBuildTasksV1(workload,request),retainedMs=performance.now()-startRetained;
      expect(native).toEqual(retained);
      expect(Object.keys(native!.tasks)).toHaveLength(names.length*2);
      console.error("Task planning comparison",JSON.stringify({projects:names.length,tasks:names.length*2,nativeMs,retainedMs}));
      const controller=new AbortController(),cancelled=createIssuedResourceControlV1(original,"test:build-task-cancel",1000,controller.signal);
      controller.abort();
      await expect(nativeTaskPlanV1(process.cwd(),graph,{tasks:["other:check"]},original,cancelled)).rejects.toThrow();
    });
  }finally{
    for(const [key,value] of Object.entries(previous)){if(value===undefined)delete process.env[key];else process.env[key]=value;}
  }
},18000);


test.skipIf(!executable)("one issued Rust execution plan matches the portable selector, target closure and literal argument oracle",async()=>{
 const {nativeExecutionPlanV1}=await import("../../../🕸️graph/🔍️projection/📡️worker/🟦️.ts");
 const {selectBuildTasksV1}=await import("../../../🧭️selection/🟦️.ts");
 const {createIssuedResourceControlV1,createScriptProcessEnvelope,withScriptProcessEnvelope}=await import("../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts");
 const validate=new Ajv({strict:true}).compile({...workerSchema,oneOf:workerSchema.oneOf.filter(row=>row.properties.operation.const==="task-execution-plan")}),keys=workerSchema.definitions.Worker.const;
 const sites=[keys.environment,keys.taskExecutionEnvironment,"SEMIO_TOOL_REPO","SEMIO_BUILD_MODE"],saved=sites.map(name=>process.env[name]);
 process.env[keys.environment]="1";process.env[keys.taskExecutionEnvironment]="1";process.env.SEMIO_TOOL_REPO=executable!;
 delete process.env.SEMIO_BUILD_MODE;
 try{
  await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"test:execution-plan",maximumElapsedMilliseconds:10000},{},Date.now()),async original=>{
   const phase=createIssuedResourceControlV1(original,"test:execution-plan",9000),db=new Database(":memory:");
   try{
    const recipients=db.query(`SELECT key AS id FROM json_each(?1) WHERE json_extract(value,'$.args')<>'[]' ORDER BY key`);
    for(const row of fixture.executionRoutes){
     const selection=row.selection as Awaited<ReturnType<Parameters<typeof nativeExecutionPlanV1>[2]>>["selection"];
     const request={selection,args:row.args??[],excludeDependencies:false};
     const wire={version:1,operation:"task-execution-plan",graph:fixture.graph,request:{...request,projectOrder:Object.keys(graph.projects),targetOrder:[...new Set(Object.values(graph.projects).flatMap(row=>Object.keys(row.targets)))]}};
     expect(validate(wire),JSON.stringify(validate.errors)).toBe(true);
     expect(validate({...wire,request:{...wire.request,tasks:["lib:compile"]}})).toBe(false);
     expect(validate({...wire,request:{...wire.request,selection:{...selection,argv:row.argv}}})).toBe(false);
     const actual=await nativeExecutionPlanV1(process.cwd(),graph,async()=>request,original,phase);
     const retained=await selectBuildTasksV1(process.cwd(),graph,row.argv,original);
     if(row.error){expect(actual).toBeUndefined();expect(()=>planBuildTasksV1(graph,retained)).toThrow(row.error);continue;}
     const expected=retained.tasks.length?planBuildTasksV1(graph,retained):{version:1 as const,selected:[],tasks:{}};
     expect(actual?.requested).toEqual(retained.tasks);
     expect(actual?.requested).toEqual(row.requested!);
     expect(actual?.args).toEqual(row.args??[]);
     expect(actual?.plan).toEqual(expected);
     expect(actual?.plan.selected).toEqual(row.selected!);
     expect(recipients.all(JSON.stringify(actual?.plan.tasks)).map(value=>(value as {id:string}).id)).toEqual(row.arguments!);
    }
   }finally{db.close();}
  });
 }finally{
  sites.forEach((key,index)=>{const value=saved[index];if(value===undefined)delete process.env[key];else process.env[key]=value;});
 }
},20000);
