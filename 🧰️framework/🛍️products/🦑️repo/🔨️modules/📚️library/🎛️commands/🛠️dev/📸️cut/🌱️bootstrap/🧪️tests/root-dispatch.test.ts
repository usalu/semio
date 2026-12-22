import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {existsSync,readFileSync} from "node:fs";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import Ajv from "ajv";
import fixture from "./root-dispatch.json" with {type:"json"};
import schema from "./root-dispatch-schema.json" with {type:"json"};

function rootSource():string{
 let root=dirname(fileURLToPath(import.meta.url));
 while(!existsSync(join(root,"🧰️framework"))){const parent=dirname(root);if(parent===root)throw Error("Workspace root required");root=parent;}
 return readFileSync(join(root,"📜️script.ts"),"utf8");
}

test("held root parent and bound child retain their scopes and cancellation",async()=>{
 expect(new Ajv().validate(schema,fixture)).toBe(true);
 const source=rootSource(),names=["heldPlaygroundCapabilitiesV1","runHeldPlaygroundParentV1","runHeldPlaygroundBoundV1"];
 const bodies=names.map(name=>{const a=source.indexOf("async function "+name),b=source.indexOf("\n/**",a);if(a<0||b<0)throw Error(name+" missing");return source.slice(a,b);});
 const code=new Bun.Transpiler({loader:"ts"}).transformSync(bodies.join("\n")).replaceAll("import(","load(");
 const db=new Database(":memory:"),key="SEMIO_SCRIPT_PROCESS_INVOCATION",saved=process.env[key],savedExit=process.exitCode,events:string[]=[],router={},runtime="/runtime",signal=new AbortController().signal;
 let phase="parent",listener:((signal:NodeJS.Signals)=>void)|undefined,cancel=false;
 const token={},invocation={control:{signal}},facts={origin:"/origin",executionRoot:runtime};
 const bootstrap={
  withHeldRuntimePlaygroundBootstrapV1:async(root:string,_args:unknown,stop:AbortSignal,body:(token:unknown,facts:unknown)=>Promise<void>)=>{expect(listener).toBeDefined();expect(root).toBe(runtime);events.push("hold");if(cancel){listener!("SIGINT");expect(stop.aborted).toBe(true);throw stop.reason;}await body(token,facts);},
  withHeldRuntimeBootstrapInvocationV1:async(actual:unknown,inv:unknown,body:()=>Promise<void>)=>{expect(actual).toBe(token);expect(inv).toBe(invocation);events.push("bind");await body();},
  withHeldRuntimeBoundCloneV1:async(inv:unknown,_control:unknown,root:string,origin:string)=>{expect(inv).toBe(invocation);expect([root,origin]).toEqual([runtime,"/origin"]);events.push("clone");},
 };
 const load=async(path:string):Promise<unknown>=>{
  if(path.includes("⚙️runtime/🏁️main"))return{onTerminationV1:(run:typeof listener)=>{listener=run;events.push("listen");return()=>events.push("unlisten");}};
  if(path.includes("🚨️policy/🧭️entrypoints"))return{
   runRootCommandWithRestartV1:async(run:()=>Promise<void>,options?:{environment?:Record<string,string>})=>{if(phase==="bound")expect(options?.environment?.[key]).toBe("parent-wire");await run();return{status:"completed"};},
   runWorkspaceScriptMain:async(_router:unknown,options:{freshCapabilities:()=>Promise<{workspaceRoot:string;codeRoot:string}>;capacityEnvironment:Record<string,string>;withReceivedInvocation:(inv:unknown,dispatch:(inv:unknown)=>Promise<void>)=>Promise<void>})=>{
    const cap=await options.freshCapabilities();expect([cap.workspaceRoot,cap.codeRoot]).toEqual(["/origin",runtime]);
    if(phase==="bound"){expect(options.capacityEnvironment[key]).toBeUndefined();expect(process.env[key]).toBeUndefined();}
    events.push("original:"+phase);await options.withReceivedInvocation(invocation,async actual=>{expect(actual).toBe(invocation);events.push("dispatch");});
   },
  };
  if(path.includes("🎛️commands/🌱️birth"))return{rootCommandFreshCapabilitiesV1:async(root:string)=>({workspaceRoot:root})};
  if(path.includes("🌡️host-capacity/🛰️resident-servers"))return{residentBuildReservationV1:()=>true,residentRootReservationV1:()=>1024};
  if(path.includes("📚️library/🏗️build/🌡️host-capacity/🟦️.ts"))return{BUILD_HOST_CAPACITY_POLICY_V1:{},withRootCommandCapacityV1:async(_label:string,body:(env:object,pending:Promise<object>)=>Promise<void>,options:{signal:AbortSignal;megabytes:number})=>{expect(options.signal).toBeInstanceOf(AbortSignal);expect(options.megabytes).toBe(1024);events.push("capacity");await body({GRANT:"1"},Promise.resolve({}));}};
  if(path.includes("🏗️build/🌡️host-capacity/🟦️.ts"))return{hostCapacityDirectoryV1:()=>"/state",readHostEstimateStoreV1:()=>({})};
  if(path.includes("🧭️routing/🟦️.ts"))return{createIssuedResourceControlV1:()=>({}),withScriptInvocationSignalV1:async(inv:unknown,stop:AbortSignal,body:(inv:unknown)=>Promise<void>)=>{expect(inv).toBe(invocation);expect(stop).toBeInstanceOf(AbortSignal);events.push("signal");await body(inv);}};
  throw Error("Unexpected import "+path);
 };
 const compare=(expected:readonly string[])=>{const oracle=db.query("select group_concat(value, ',') as trace from (select value from json_each(?1) order by cast(key as integer))").get(JSON.stringify(expected)) as {trace:string};expect(events.join()).toBe(oracle.trace);};
 try{
  delete process.env[key];
  const [parent,bound]=new Function("load","router","WORKSPACE_ROOT","SCRIPT_PROCESS_INVOCATION_ENV",code+";return [runHeldPlaygroundParentV1,runHeldPlaygroundBoundV1]")(load,router,runtime,key);
  const args=["dev","playground","x"];
  await parent(args,bootstrap);phase="bound";process.env[key]="parent-wire";await bound(args,bootstrap,token,"/origin",signal);expect(process.env[key]).toBe("parent-wire");compare(fixture.normal);
  events.length=0;phase="parent";cancel=true;delete process.env[key];await parent(args,bootstrap);expect(process.exitCode).toBe(130);compare(fixture.cancel);
 }finally{db.close();process.exitCode=savedExit??0;if(saved===undefined)delete process.env[key];else process.env[key]=saved;}
});

test("the root lazy loaders cover the entire declared command registry",()=>{
 const source=rootSource(),start=source.indexOf("const router = registerRootCommandsV1("),end=source.indexOf("}, async (command, segments, invocation)",start);
 expect(start).toBeGreaterThanOrEqual(0);expect(end).toBeGreaterThan(start);
 const entries=[...source.slice(start,end).matchAll(/^\s+([a-z]+): async/gmu)].map(row=>row[1]!);
 let root=dirname(fileURLToPath(import.meta.url));while(!existsSync(join(root,"🧰️framework")))root=dirname(root);
 const registry=JSON.parse(readFileSync(join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🗂️registry/🔣️.json"),"utf8")) as {commands:{id:string;module:string;export:string}[]},db=new Database(":memory:");
 try{
  const difference=db.query("select value from json_each(?1) where value not in (select value from json_each(?2)) union all select value from json_each(?2) where value not in (select value from json_each(?1))").all(JSON.stringify(registry.commands.map(row=>row.id)),JSON.stringify(entries));
  expect(difference).toEqual([]);const owner=registry.commands.find(row=>row.id==="components");expect(owner?.export).toBe("ComponentsScript");
  expect(readFileSync(join(root,owner!.module),"utf8")).toContain("class ComponentsScript");expect(source.slice(start,end)).toContain(".ComponentsScript");
 }finally{db.close();}
});

test("prepared route accepts only the live or invocation-bound workspace",async()=>{
 const [fixture,schema,ts,path]=await Promise.all([import("./bound-route.json"),import("./bound-route-schema.json"),import("typescript"),import("node:path")]);expect(new Ajv().validate(schema.default,fixture.default)).toBe(true);let workspace=dirname(fileURLToPath(import.meta.url));while(!existsSync(join(workspace,"🧰️framework")))workspace=dirname(workspace);const file=readFileSync(join(workspace,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🟦️.ts"),"utf8"),tree=ts.createSourceFile("dev.ts",file,ts.ScriptTarget.Latest,true);let declaration:import("typescript").VariableDeclaration|undefined;const conditions:string[]=[];const visit=(node:import("typescript").Node)=>{if(ts.isVariableDeclaration(node)&&node.name.getText(tree)==="boundPlayground")declaration=node;if(ts.isIfStatement(node)&&node.expression.getText(tree).includes("boundPlayground"))conditions.push(node.expression.getText(tree));ts.forEachChild(node,visit);};visit(tree);expect(declaration?.initializer).toBeDefined();expect(conditions).toHaveLength(2);const expression=declaration!.initializer!.getText(tree).replace('import("./📸️cut/🌱️bootstrap/🟦️.ts")',"Promise.resolve(bootstrap)"),db=new Database(":memory:");try{for(const row of fixture.default){let checks=0;const bootstrap={requireHeldBoundRuntimePlaygroundV1:()=>{checks++;return row.proof;}},request={sourceCut:row.sourceCut},actualWorkspace=path.resolve("/origin"),implementationRoot=row.same?actualWorkspace:path.resolve("/bound"),compute=new Function("request","workspace","argv","bootstrap","resolve","return async function(){return "+expression+";}")(request,actualWorkspace,[],bootstrap,path.resolve),value=await compute.call({implementationRoot,invocation:{}}),prepared=row.sourceCut&&(row.same||value),oracle=db.query("select (?1 and not ?2 and ?3) bound, (?1 and (?2 or (?1 and not ?2 and ?3))) prepared").get(Number(row.sourceCut),Number(row.same),Number(row.proof)) as {bound:number;prepared:number};expect(Boolean(value)).toBe(row.bound);expect(Boolean(prepared)).toBe(row.prepared);expect([Number(Boolean(value)),Number(Boolean(prepared))]).toEqual([oracle.bound,oracle.prepared]);expect(checks).toBe(row.checks);}}finally{db.close();}
});
