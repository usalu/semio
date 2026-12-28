import{fileURLToPath}from"node:url";
import {observeImplementationDriftV1} from "../../🧭️implementation-drift/🟨️.mjs";
import{captureBoundedSourceRevisionV1,physicalSourceOriginV1}from"../../📥️inputs/🔏️revision/🟨️.mjs";
import {createHash} from "node:crypto";
import {isAbsolute,resolve} from "node:path";
import {conformsOwnerContractV1 as conforms} from "../../📤️arguments/🟨️.mjs";
import {sameWorkspaceCheckoutV1} from "../../../⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🧊️frozen-origin/🟨️.mjs";
import { refuseBuildV1 } from "../../📖️texts/🟦️.ts";
const origin=physicalSourceOriginV1(import.meta.url,import.meta.semioPhysicalSourceURL),registryPath=new URL("../../🔌️backends/📋️registry/🔣️.json",origin),nativeCallers=JSON.parse(captureBoundedSourceRevisionV1(fileURLToPath(registryPath),65536,true).text).backends.filter(row=>row.nativeCaller).map(row=>({id:row.id,namespace:row.nativeCaller.namespace,url:new URL(row.nativeCaller.schema,new URL("../../🔌️backends/🟦️.ts",origin))}));
const authorityPaths=[new URL(physicalSourceOriginV1(import.meta.url,import.meta.semioPhysicalSourceURL)),new URL("./🧬️schema/🔣️.json",physicalSourceOriginV1(import.meta.url,import.meta.semioPhysicalSourceURL)),new URL("../../🧬️schema/📥️caller.json",physicalSourceOriginV1(import.meta.url,import.meta.semioPhysicalSourceURL)),registryPath,...nativeCallers.map(row=>row.url)],authorityCaptures=authorityPaths.map((path,index)=>captureBoundedSourceRevisionV1(fileURLToPath(path),index===0?8388608:65536,index!==0)),schema=JSON.parse(authorityCaptures[1].text),callerSchema=JSON.parse(authorityCaptures[2].text),nativeSchemas=new Map(nativeCallers.map((row,index)=>[row.id,{namespace:row.namespace,schema:JSON.parse(authorityCaptures[4+index].text)}])),authority=(captured=false)=>createHash("sha256").update(JSON.stringify(authorityPaths.map((path,index)=>(captured?authorityCaptures[index]:captureBoundedSourceRevisionV1(fileURLToPath(path),index===0?8388608:65536)).sha256))).digest("hex"),loadedAuthority=authority(true);
/** 🔏️ Binds projected authority to the actual evaluated helper and closed contracts. */
export function buildOrchestrationSourceIdentityV1(){return observeImplementationDriftV1("orchestration",loadedAuthority,authority);}
const contextContract={...schema.definitions.Context,properties:{...schema.definitions.Context.properties,task:schema.definitions.Task,targets:{...schema.definitions.Context.properties.targets,items:{...schema.definitions.Context.properties.targets.items,properties:{...schema.definitions.Context.properties.targets.items.properties,delegation:{anyOf:[{type:"null"},schema,schema.definitions.Operation]}}}}}};
const key=task=>task.project+":"+task.target,request=task=>["repo","run",key(task)+(task.configuration?":"+task.configuration:"")];
const childSelections=({project,target,configuration})=>{
 const modes=configuration==="build-mode"?["prototype","release"]:[configuration];
 return modes.map(mode=>mode===undefined?{project,target}:{project,target,configuration:mode});
};
const childRequest=(child,mode)=>[...request({...child,configuration:child.configuration==="build-mode"?mode:child.configuration}),...(child.skipCache?["--skip-cache"]:[]),...(child.outputStyle?["--output="+child.outputStyle]:[])];
function task(value){if(!conforms(schema.definitions.Task,value)||value.configuration!==undefined&&!["prototype","release"].includes(value.configuration))throw Error("Closed neutral orchestration task required");return value;}
function context(value){
 if(!conforms(contextContract,value))throw Error("Closed neutral orchestration context required");
 const targets=new Map();for(const row of value.targets){const id=key(row);if(targets.has(id))throw Error("Unique neutral orchestration targets required");targets.set(id,row);}
 const visited=new Set(),active=new Set();const visit=selection=>{task(selection);const id=key(selection);if(active.has(id))throw Error("Neutral orchestration delegation cycle");if(visited.has(id))return;const row=targets.get(id);if(!row)throw Error("Declared neutral child target required");active.add(id);if(row.delegation&&new Set((row.delegation.children??[]).map(key)).size!==(row.delegation.children??[]).length)throw Error("Unique neutral orchestration children required");for(const child of row.delegation?.children??[])for(const selected of childSelections(child))visit(selected);active.delete(id);visited.add(id);};visit(value.task);
 if(visited.size!==targets.size||!targets.get(key(value.task)).delegation)throw Error("Exact neutral orchestration closure required");return value;
}
/** 🪆️ Tells whether an execution declaration is an orchestration that delegates, either to bounded child tasks or to exactly one declared Repo operation. */
export function buildOrchestrationDelegatesV1(execution){return execution?.kind==="orchestration"&&(execution.children!==undefined||execution.operation!==undefined);}
/** 🧭️ Captures only the bounded declared task closure from one admitted graph. */
export function buildOrchestrationContextV1(projects,selection){
 buildOrchestrationSourceIdentityV1();
 task(selection);const root=projects[selection.project]?.targets?.[selection.target]?.metadata?.semio?.execution;if(!buildOrchestrationDelegatesV1(root))return;
 const targets=[],seen=new Set(),active=new Set();const visit=selected=>{task(selected);const id=key(selected);if(active.has(id))throw Error("Neutral orchestration delegation cycle");const declaration=projects[selected.project]?.targets?.[selected.target];if(!declaration)throw Error("Declared neutral child target required");if(selected.configuration!==undefined){const configured=declaration.configurations?.[selected.configuration];if(!configured)throw Error("Declared neutral child configuration required");if(Object.keys(configured).some(key=>key!=="execution")||!configured.execution||Object.hasOwn(configured.execution,"kind")||Object.hasOwn(configured.execution,"nativeOwnerCommand"))throw Error("Neutral orchestration configuration authority changed");}if(seen.has(id))return;const execution=declaration.metadata?.semio?.execution,delegation=buildOrchestrationDelegatesV1(execution)?execution:null;if(delegation&&!conforms(delegation.operation!==undefined?schema.definitions.Operation:schema,delegation))throw Error("Closed neutral orchestration declaration required");if(targets.length>=schema.definitions.Policy.const.maximumChildren)throw Error("Bounded neutral orchestration closure required");active.add(id);seen.add(id);targets.push({project:selected.project,target:selected.target,delegation:delegation?JSON.parse(JSON.stringify(delegation)):null});for(const child of delegation?.children??[])for(const selected of childSelections(child))visit(selected);active.delete(id);};visit(selection);return context({version:1,task:{...selection},targets});
}
/** 🧬️ Binds the exact immutable graph admission separately from delegated launch arguments. */
export function buildOrchestrationGraphIdentityV1(graph,path,digest){
 const identity={version:1,path,digest,selectionDigest:createHash("sha256").update(JSON.stringify(graph.admission?.selection??null)).digest("hex")};
 if(!conforms(callerSchema.properties.parentGraph,identity)||!isAbsolute(path))throw Error("Original parent Graph identity required");
 return Object.freeze(identity);
}
/** 📤️ Projects task data before child birth without issuing or changing an in-process Original. */
export function projectBuildOrchestrationCapabilitiesV1(envelope,workspaceRoot,tool,value,now,parentGraph){
 buildOrchestrationSourceIdentityV1();
 const admitted=context(value),caller=envelope?.capabilities,policy=envelope?.policy;
 if(!Number.isFinite(now)||!envelope||Object.keys(envelope).sort().join(",")!=="capabilities,deadlineEpochMilliseconds,policy,version"||envelope.version!==1||!policy||Object.keys(policy).sort().join(",")!=="maximumElapsedMilliseconds,owner,version"||policy.version!==1||typeof policy.owner!=="string"||!policy.owner||!Number.isSafeInteger(policy.maximumElapsedMilliseconds)||policy.maximumElapsedMilliseconds<0||(policy.maximumElapsedMilliseconds===0?envelope.deadlineEpochMilliseconds!==null:!Number.isSafeInteger(envelope.deadlineEpochMilliseconds)||envelope.deadlineEpochMilliseconds<=now||envelope.deadlineEpochMilliseconds-now>policy.maximumElapsedMilliseconds))throw Error("Original orchestration envelope required");
 if(typeof tool!=="string"||!/^[a-z][a-z0-9-]{0,31}$/u.test(tool)||resolve(workspaceRoot)!==workspaceRoot||!(conforms(callerSchema,caller)&&caller.tool===tool&&caller.arguments[0]==="repo"||nativeSchemas.has(tool)&&conforms(nativeSchemas.get(tool).schema,caller)&&caller.arguments[0]===nativeSchemas.get(tool).namespace)||!sameWorkspaceCheckoutV1(caller,workspaceRoot))throw Error("Original orchestration caller required");
 const row=admitted.targets.find(row=>key(row)===key(admitted.task)).delegation,operation=row.operation&&["repo",...row.operation],parent=operation??request(admitted.task),children=row.children??[],launches=operation?[operation]:[parent,...children.map(child=>childRequest(child,caller.buildMode))];
 for(const selected of[admitted.task,...children])if(selected.configuration!==undefined&&selected.configuration!=="build-mode"&&selected.configuration!==caller.buildMode)throw Error("Original orchestration build mode changed");
 if(parentGraph!==undefined&&(!conforms(callerSchema.properties.parentGraph,parentGraph)||!isAbsolute(parentGraph.path)))throw Error("Original parent Graph identity required");
 const result={tool,workspaceRoot,codeRoot:caller.codeRoot,...caller.originalRoot===undefined?{}:{originalRoot:caller.originalRoot},arguments:parent,selection:parent,buildMode:caller.buildMode,native:caller.native,launches,...parentGraph===undefined?{}:{parentGraph:Object.freeze({...parentGraph})},...caller.siteSourceGrant?.target===key(admitted.task)?{siteSourceGrant:Object.freeze({...caller.siteSourceGrant})}:{}};if(!conforms(callerSchema,result))throw Error("Closed neutral orchestration caller required");return result;
}

/** 🔏️ Compares the entire bounded declaration closure with its immutable portable graph. */
export function requireBuildOrchestrationContextV1(projects,value){const actual=context(value),expected=buildOrchestrationContextV1(projects,actual.task);if(!expected||JSON.stringify(expected)!==JSON.stringify(actual))throw refuseBuildV1("failed","caller.immutable-neutral-orchestration-closure-changed");return expected;}
