import{expect,test}from"bun:test";
import{existsSync,readFileSync}from"node:fs";
import{WALK_FARM_CHILD_MODULES_V1,WALK_FARM_CHILD_ROLE_V1,WALK_FARM_CHILD_VARIABLE_V1,capturedWalkFarmLaunchV1,runCapturedWalkFarmChildV1}from"../🟨️.mjs";

/** 🪆️ Contract: a captured walk child starts from the parent's snapshot with the walk child role, the root and deriver name as variables, and its snapshot file is gone after cleanup.
 * @see ../🟨️.mjs */
test("a captured walk launch carries the snapshot, the role and the root, and cleans up once",()=>{
 const launch=capturedWalkFarmLaunchV1({command:"/node",arguments:["/loader.js","abc"],environment:{A:"1"},implementation:"abc",text:()=>"{\"snapshot\":1}"},{root:"/ws",moduleName:"owner-deriver"});
 expect(launch.command).toBe("/node");expect(launch.arguments).toEqual(["/loader.js","abc",WALK_FARM_CHILD_ROLE_V1]);
 expect(launch.environment.A).toBe("1");expect(JSON.parse(launch.environment[WALK_FARM_CHILD_VARIABLE_V1]!)).toEqual({root:"/ws",module:"owner-deriver"});
 const file=launch.environment.SEMIO_GRAPH_WORKER_SNAPSHOT!;expect(readFileSync(file,"utf8")).toBe("{\"snapshot\":1}");
 launch.cleanup();launch.cleanup();expect(existsSync(file)).toBe(false);
});
test("a captured walk launch without a deriver name serves the inference deriver",()=>{
 const launch=capturedWalkFarmLaunchV1({command:"/node",arguments:[],environment:{},implementation:"abc",text:()=>"{}"},{root:"/ws"});
 expect(JSON.parse(launch.environment[WALK_FARM_CHILD_VARIABLE_V1]!)).toEqual({root:"/ws",module:null});launch.cleanup();
});
test("a captured walk child without a root or with an unregistered deriver name refuses in English and German",async()=>{
 await expect(runCapturedWalkFarmChildV1({})).rejects.toThrow(/required.*nötig/u);
 await expect(runCapturedWalkFarmChildV1({[WALK_FARM_CHILD_VARIABLE_V1]:JSON.stringify({root:"/ws",module:"x"})})).rejects.toThrow(/registered.*registrierten/u);
});
test("the registry names the owner deriver and nothing else, and every entry is a deriver the child can open",async()=>{
 expect(Object.keys(WALK_FARM_CHILD_MODULES_V1)).toEqual(["owner-deriver"]);
 expect(typeof (await WALK_FARM_CHILD_MODULES_V1["owner-deriver"]!()).openDeriverV1).toBe("function");
});
