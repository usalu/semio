import{expect,test}from"bun:test";
import{EventEmitter}from"node:events";
import{readFileSync}from"node:fs";
import{PassThrough}from"node:stream";
import{WALK_FARM_CHILD_MODULES_V1,WALK_FARM_CHILD_ROLE_V1,WALK_FARM_CHILD_VARIABLE_V1,capturedWalkFarmLaunchV1}from"../../🪆️captured/🟨️.mjs";
import{createWalkFarmV1}from"../../🟨️.mjs";

const launch=Object.freeze({command:"/bin/bun",arguments:Object.freeze(["/loaders/abc.loader.js","d1g3st"]),environment:Object.freeze({BUN_RUNTIME_TRANSPILER_CACHE_PATH:"0"}),implementation:"d1g3st",text:()=>'{"snapshot":"bytes"}'});
type Call={command:string;args:readonly string[];env:Record<string,string|undefined>};
const recorder=()=>{const calls:Call[]=[];const spawn=(command:string,args:readonly string[],options:{env:Record<string,string|undefined>})=>{calls.push({command,args,env:options.env});const child=Object.assign(new EventEmitter(),{stdout:new PassThrough(),stdin:new PassThrough(),pid:1,kill:()=>true,unref:()=>undefined});return child;};return{calls,spawn:spawn as never};};

/** 🧪️ A walk child of a captured parent starts from the snapshot of that parent: the loader, the digest and the role alone, the private snapshot file, the root and the registered module name; never a path of the live tree. */
test("a captured walk child starts from the parent snapshot and its role",()=>{
 const started=capturedWalkFarmLaunchV1(launch,{root:"/work",moduleName:"owner-deriver"});
 expect([started.command,...started.arguments]).toEqual(["/bin/bun","/loaders/abc.loader.js","d1g3st",WALK_FARM_CHILD_ROLE_V1]);
 expect(JSON.parse(started.environment[WALK_FARM_CHILD_VARIABLE_V1]!)).toEqual({root:"/work",module:"owner-deriver"});
 expect(readFileSync(started.environment.SEMIO_GRAPH_WORKER_SNAPSHOT!,"utf8")).toBe('{"snapshot":"bytes"}');
 expect(started.environment.BUN_RUNTIME_TRANSPILER_CACHE_PATH).toBe("0");
 expect(JSON.parse(capturedWalkFarmLaunchV1(launch,{root:"/work"}).environment[WALK_FARM_CHILD_VARIABLE_V1]!)).toEqual({root:"/work",module:null});
 expect(()=>capturedWalkFarmLaunchV1(launch,{root:"/work",moduleName:"nothing"})).toThrow("Registered walk farm child module required");
 expect(Object.keys(WALK_FARM_CHILD_MODULES_V1)).toEqual(["owner-deriver"]);
});

/** 🧪️ The farm hands the captured launch to its spawn: every child it starts is the loader with the role, whatever the live tree holds; without a launch, a captured farm with a file module and no registered name refuses, a farm without a launch starts the files exactly as before. */
test("the farm starts captured children from the launch and file children without one",()=>{
 const captured=recorder(),farm=createWalkFarmV1({root:"/work",size:2,launch,moduleName:"owner-deriver",module:"/live/deriver.mjs",spawn:captured.spawn});farm.warm();farm.close();
 expect(captured.calls).toHaveLength(2);
 for(const call of captured.calls){expect([call.command,...call.args]).toEqual(["/bin/bun","/loaders/abc.loader.js","d1g3st",WALK_FARM_CHILD_ROLE_V1]);expect(JSON.parse(call.env[WALK_FARM_CHILD_VARIABLE_V1]!)).toEqual({root:"/work",module:"owner-deriver"});expect(call.env.SEMIO_GRAPH_WORKER_SNAPSHOT).toBeString();}
 const files=recorder(),plain=createWalkFarmV1({root:"/work",size:1,spawn:files.spawn});plain.warm();plain.close();
 expect(files.calls[0]!.args[0]).toMatch(/👷️child\/🟨️\.mjs$/u);expect(files.calls[0]!.args.slice(1)).toEqual(["/work"]);expect(files.calls[0]!.env[WALK_FARM_CHILD_VARIABLE_V1]).toBeUndefined();
 expect(()=>createWalkFarmV1({root:"/work",size:1,launch,module:"/live/deriver.mjs",spawn:recorder().spawn})).toThrow("registered deriver name");
 const none=recorder(),nulled=createWalkFarmV1({root:"/work",size:1,launch:null,spawn:none.spawn});nulled.warm();nulled.close();
 expect(none.calls[0]!.args[0]).toMatch(/👷️child\/🟨️\.mjs$/u);
});
