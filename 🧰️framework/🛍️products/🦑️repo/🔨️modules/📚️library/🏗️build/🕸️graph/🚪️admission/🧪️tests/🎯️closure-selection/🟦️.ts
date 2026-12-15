/** 🎯️ Contract: the `closure` selection admits exactly the owners of the closure of its roots: the same admission as the `tasks` selection of the same roots, and the owners an independent walk of the declared task edges of the whole graph reaches from them (the whole-graph plan restricted to the closure, never the unrelated owners); the observations are asked only of those owners.
 * @see ../../🟦️.ts `closeBuildOwnerAdmissionV1`
 * @see ../../../💽️persist/🟨️.mjs `closureOwnersV1` */
import {expect,test} from "bun:test";
import {closeBuildOwnerAdmissionV1,readBuildGraphSelectionV1,type BuildOwnerRegistryV1} from "../../🟦️.ts";
import {closureOwnersV1} from "../../../💽️persist/🟨️.mjs";
import fixture from "./🔣️.json" with {type:"json"};

type Rows=Record<string,{targets:Record<string,string[]>}>;
/** 🎯️ The owner rows of a vector with every target as the list of targets it depends on. */
const rowsOfV1=(rows:object):Rows=>Object.fromEntries(Object.entries(rows).map(([owner,known])=>[owner,{targets:Object.fromEntries(Object.entries("targets" in known&&typeof known.targets==="object"&&known.targets!==null?known.targets:{}).map(([target,dependsOn])=>[target,Array.isArray(dependsOn)?dependsOn.filter((entry):entry is string=>typeof entry==="string"):[]]))}]));
const registry=(names:readonly string[]):BuildOwnerRegistryV1=>({version:1,owners:names.map(name=>({name,root:name,manifest:name+"/📋️project.json",packages:[]})),catalogProviders:[]});
const inspectOf=(rows:Rows,dependencies:Record<string,string[]>,calls:string[])=>async(owner:{name:string})=>{
 calls.push(owner.name);
 const known=rows[owner.name]!;
 return {project:{name:owner.name,targets:Object.fromEntries(Object.entries(known.targets).map(([target,dependsOn])=>[target,{dependsOn}]))},files:[],dependencies:dependencies[owner.name]??[]};
};
const reachOf=(rows:Rows,dependencies:Record<string,string[]>)=>{
 const reach:Record<string,string[]>={};
 for(const [owner,known] of Object.entries(rows))for(const [target,dependsOn] of Object.entries(known.targets))reach[owner+":"+target]=dependsOn.flatMap(entry=>entry.startsWith("^")?(dependencies[owner]??[]).map(next=>next+":"+entry.slice(1)):entry.includes(":")?[entry]:[owner+":"+entry]).filter(next=>reach[next]!==undefined||rows[next.split(":")[0]!]?.targets[next.split(":")[1]!]!==undefined);
 return reach;
};

for(const workspace of fixture.workspaces)test("closure selection equals tasks selection and the whole plan restricted to the closure: "+workspace.name,async()=>{
 const rows=rowsOfV1(workspace.rows),dependencies=(workspace as {dependencies?:Record<string,string[]>}).dependencies??{},names=Object.keys(rows),roots=workspace.roots.map(([project,target])=>({project:project!,target:target!}));
 const closureCalls:string[]=[],tasksCalls:string[]=[],allCalls:string[]=[];
 const closure=await closeBuildOwnerAdmissionV1(readBuildGraphSelectionV1({kind:"closure",roots}),registry(names),inspectOf(rows,dependencies,closureCalls));
 const tasks=await closeBuildOwnerAdmissionV1(readBuildGraphSelectionV1({kind:"tasks",tasks:roots}),registry(names),inspectOf(rows,dependencies,tasksCalls));
 const whole=await closeBuildOwnerAdmissionV1(readBuildGraphSelectionV1({kind:"all"}),registry(names),inspectOf(rows,dependencies,allCalls));
 expect(closure).toEqual(tasks);expect(closureCalls).toEqual(tasksCalls);
 const reach=reachOf(rows,dependencies),nodes=closureOwnersV1(reach,roots.map(root=>root.project+":"+root.target)),restricted=[...new Set(nodes.map(node=>node.split(":")[0]!))].sort();
 expect([...closure.owners].sort()).toEqual(restricted);
 expect(whole.owners.length).toBe(names.length);
 expect(restricted.length).toBeLessThan(names.length);
 expect([...new Set(closureCalls)].sort()).toEqual(restricted);
 for(const owner of restricted)expect([...closure.targets[owner]!].sort()).toEqual(nodes.filter(node=>node.startsWith(owner+":")).map(node=>node.slice(owner.length+1)).sort());
});

test("a closure selection is canonical, closed and distinct from tasks in its scope key",()=>{
 const a=readBuildGraphSelectionV1({kind:"closure",roots:[{project:"b",target:"t"},{project:"a",target:"t"}]});
 expect(a).toEqual({kind:"closure",roots:[{project:"a",target:"t"},{project:"b",target:"t"}]});
 expect(()=>readBuildGraphSelectionV1({kind:"closure",roots:[]})).toThrow();
 expect(()=>readBuildGraphSelectionV1({kind:"closure",roots:[{project:"a",target:"t"}],excludeDependencies:true})).toThrow();
});
