import{P,fail,aborted}from"../🧱️guards/🟨️.mjs";
import{compareCodePointsV1}from"../🧮️fact-codec/🟨️.mjs";
import schema from"../🧬️schema/🔣️.json"with{type:"json"};

/** 🔌️ Admits bounded consumer external roots without changing their sealed package identity. */
export function readGenerationExternalInputsV1(value){const rule=schema.definitions.ExternalInputs;if(!Array.isArray(value))throw fail("Bounded external input references required: received "+(value===null?"null":typeof value),"GENERATION_EXTERNAL_INPUTS");if(value.length>rule.maxItems)throw fail("Bounded external input references required: "+value.length+" items exceed "+rule.maxItems,"GENERATION_EXTERNAL_INPUTS");const bad=value.findIndex(name=>{if(typeof name!=="string"||!name.length)return true;let length=0;for(const point of name)if(++length>rule.items.maxLength)return true;return false;});if(bad>=0)throw fail("Bounded external input references required: item "+bad+" is "+(typeof value[bad]==="string"?(value[bad].length?"longer than "+rule.items.maxLength:"empty"):typeof value[bad]),"GENERATION_EXTERNAL_INPUTS");return Object.freeze([...new Set(value)].sort(compareCodePointsV1));}
/** 🏷️ Resolves exact external keys before root npm package references, including scoped names. */
export function resolveGenerationExternalInputV1(nodes,name){if(Object.hasOwn(nodes??{},name))return name;const canonical="npm:"+name;return Object.hasOwn(nodes??{},canonical)?canonical:undefined;}

/** 🧺️ Walks the declared outgoing edges using one held generation's owner and fragment facts. */
export async function walkGenerationClosureV1(roots,{has,ownerNames,read},neighbors=fragment=>fragment.edges.map(edge=>edge.target)){
 const seen=new Set();let frontier=[...new Set(roots)];
 while(frontier.length){
  const batch=[...new Set(frontier.filter(name=>!seen.has(name)))];frontier=[];
  for(const name of batch){if(!has(name))throw fail("Unknown project in the closure: "+name,"GENERATION_UNKNOWN_OWNER");seen.add(name);}
  const loaded=await read(batch);
  for(const fragment of loaded)for(const target of neighbors(fragment)){
   if(target==="*"){for(const name of ownerNames())if(!seen.has(name))frontier.push(name);}
   else if(has(target)&&!seen.has(target))frontier.push(target);
  }
 }
 return seen;
}

/**
  * 🌊️ Streams the graph of exactly the owners in `names` (every owner without it) fragment by fragment: `nodes()` yields `[name, node]` in code point order while at most `readConcurrency` fragments are resident, so a consumer that drops what it was given keeps the resident state independent of the number of owners; `finish()` answers the rest (dependencies, external nodes, unavailable projects, generation, membership) once the nodes were consumed. Nodes and edges come from fragments only, so unrelated owners are never read; the external nodes are those the selected owners' edges reach plus those their inputs (target inputs and named input groups) name in `externalDependencies` (a task hash needs the node of every external dependency it lists, edge or not).
  */
 export function assembleGenerationStreamV1(manifest,{names,externalInputs=[],compare=(a,b)=>a<b?-1:a>b?1:0,signal,progress}={}, {readGlobal,readFragment}){
  if(!manifest)throw fail("A sealed generation is required","GENERATION_EMPTY");
  const wanted=(names?[...new Set(names)]:Object.keys(manifest.owners)).sort(compareCodePointsV1),keep=names?new Set(wanted):undefined;
  for(const name of wanted)if(!manifest.owners[name])throw fail("Unknown project in the closure: "+name,"GENERATION_UNKNOWN_OWNER");
  const inputRoots=readGenerationExternalInputsV1(externalInputs),unavailable=[],edges=new Map(),roots=[],referenced=new Set(inputRoots);let global,drained=false,started=false;
  const referenceExternalInputs=value=>{if(Array.isArray(value)){for(const item of value)referenceExternalInputs(item);}else if(value&&typeof value==="object"){for(const[key,item]of Object.entries(value)){if(key==="externalDependencies"&&Array.isArray(item)){for(const name of item)if(typeof name==="string")referenced.add(name);}else referenceExternalInputs(item);}}};
  async function*nodes(){
   if(started)throw fail("The node stream of an assembly is read once","GENERATION_STREAM_USED");started=true;
   global=await readGlobal();
   for(const name of inputRoots)if(resolveGenerationExternalInputV1(global.externalNodes,name)===undefined)throw fail("Unknown external input in the sealed generation: "+name,"GENERATION_UNKNOWN_EXTERNAL");
   await progress?.({phase:"assembly",done:0,total:wanted.length});
   const pending=[];let next=0,done=0;
   const launch=()=>{while(pending.length<P.readConcurrency&&next<wanted.length){const name=wanted[next++],job=readFragment(name).then(fragment=>{if(!fragment)throw fail("Fragment of "+name+" is missing","GENERATION_INCOMPLETE");return fragment;});job.catch(()=>{});pending.push(job);}};
   launch();
   while(pending.length){
    aborted(signal);const fragment=await pending.shift();launch();
    roots.push(fragment.root);
    for(const edge of fragment.edges)if(!keep||keep.has(edge.target)||global.externalNodes?.[edge.target]!==undefined)edges.set(JSON.stringify(edge),edge);
    if(fragment.kind==="project"){referenceExternalInputs(fragment.node);yield[fragment.name,fragment.node];}else unavailable.push(fragment.node);
    await progress?.({phase:"assembly",done:++done,total:wanted.length});
   }
   drained=true;
  }
  async function finish(){
   if(!drained)throw fail("The node stream must be consumed before the assembly is finished","GENERATION_STREAM_OPEN");
   const external=new Set();
   if(keep){
    for(const edge of edges.values())if(global.externalNodes?.[edge.target]!==undefined)external.add(edge.target);
    for(const name of referenced){const canonical=resolveGenerationExternalInputV1(global.externalNodes,name);if(canonical!==undefined)external.add(canonical);}
    let grown=true;
    while(grown){grown=false;for(const edge of global.edges??[])if((keep.has(edge.source)||external.has(edge.source))&&(keep.has(edge.target)||global.externalNodes?.[edge.target]!==undefined)){edges.set(JSON.stringify(edge),edge);if(global.externalNodes?.[edge.target]!==undefined&&!external.has(edge.target)){external.add(edge.target);grown=true;}}}
   }else for(const edge of global.edges??[])edges.set(JSON.stringify(edge),edge);
   const sorted=[...edges.entries()].sort(([a],[b])=>compare(a,b)).map(([,edge])=>edge);
   const externalNodes=Object.fromEntries(Object.entries(global.externalNodes??{}).filter(([key])=>!keep||external.has(key)));
   const rows=[...(global.unavailable??[]),...unavailable].filter(row=>!keep||roots.some(root=>row.root===root||row.root.startsWith(root+"/")));
   return{dependencies:sorted,externalNodes,unavailable:rows.sort((a,b)=>compareCodePointsV1(a.root,b.root)),generation:manifest.generation,membership:manifest.membership};
  }
  return Object.freeze({nodes,finish});
 }
