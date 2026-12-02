import{compareCodePointsV1}from"../🧮️fact-codec/🟨️.mjs";
export{createComponentValidityV1}from"../🧩️environment-components/🟨️.mjs";

/** 🪡️ Whether the row of an owner carries the digest of the environment components its edges read; a row without one is vouched for by nothing and counts as stale wherever no judge of the present environment is at hand (plan and compute spec). */
export const stampedV1=(name,row)=>typeof row.edgesReads==="string";

/** 🪡️ The owners of a stored owner table whose edges `holds(name,row)` does not vouch for (a component their edges read moved, or the row is unstamped), in code point order, except the owners in `pending`. Tagged owners (tests, policies) are rediscovered as a group and cannot get their edges again alone, so they are listed apart in `tagged`. Edges depend on the owner table and the package index of the environment and on the owner's own stored node, never on its inference facts, so an owner in `edges` needs no inference. */
export function staleEdgeOwnersV1(owners,holds,pending=[]){
 const edges=[],tagged=[],later=new Set(pending);
 for(const name of Object.keys(owners).sort(compareCodePointsV1))if(!later.has(name)&&!holds(name,owners[name]))(owners[name].tag?tagged:edges).push(name);
 return{edges,tagged};
}

/** 🪡️ What a compute spec says about stale edges: the untagged owners of `owners` that carry no component digest or are listed in `known` (the owners the previous round of this read left stale), without those the build infers anyway (`inferred`), as `{edgeStale}`, nothing when there are none. The compute gives them their edges again in the same pass. */
export function edgeStaleSpecV1(owners,inferred,known=[]){
 const skip=new Set(inferred),listed=new Set(known),edgeStale=staleEdgeOwnersV1(owners,(name,row)=>stampedV1(name,row)&&!listed.has(name)).edges.filter(name=>!skip.has(name));
 return edgeStale.length?{edgeStale}:{};
}

/** 🩹️ What a build does about owners that are still stale after its compute (owners `pending` for inference in a later wave of the read are never stale: their wave infers them under the then published environment). Every stale untagged owner is first given its edges again without inference (`edges`); an owner that stayed stale under the same environment although it was given its edges, and every stale tagged owner, is inferred (`infer`) once per environment; whatever is left after both has nothing left to try and the caller refuses the publication with the diagnosis. `tried` and `inferred` are the names (arrays or sets) or the maps name to environment of earlier rounds, so a moving environment starts every owner afresh and a round that repairs nothing for an owner is never repeated for it; `limit` only bounds the number of rounds of a read against a runaway. A cold build tries nothing. */
export function edgeHealPlanV1({owners,component,environment,cold,healed,tried,inferred,pending=[],limit=64}){
 if(cold||healed>=limit)return{edges:[],infer:[]};
 const{edges,tagged}=staleEdgeOwnersV1(owners,component.holds,pending),seen=(source,name)=>source instanceof Map?source.get(name)===environment:Array.isArray(source)?source.includes(name):source instanceof Set&&source.has(name);
 return{edges:edges.filter(name=>!seen(tried,name)),infer:[...tagged,...edges.filter(name=>seen(tried,name))].filter(name=>!seen(inferred,name)).sort(compareCodePointsV1)};
}

/** 🚧️ Refuses, with `fail`, a publication whose owner table still holds edges that the components of the environment do not vouch for (`component.holds`), naming the first such owner and every flag that says which path left it behind (`wave` the owners of this wave, `returned`, `dropped` and `carried` the owners the compute answered for, `before` the owner table before the wave, `previous` the environment it was read for, `spec` the compute spec: the diagnosis ends with the stub kind and tag of the owner, whether the spec named it stale, in the wave, or under a discovered path, and the counts of discovered paths and stubs). */
export function requireEdgesHoldV1({owners,component,environment,fail,wave,returned,dropped,carried,cold,repair,healed,resumed,before,previous,spec,pending=[]}){
 const later=new Set(pending);
 for(const[name,row]of Object.entries(owners))if(!later.has(name)&&!component.holds(name,row))throw fail("Every owner needs edges of the published environment: "+name+" ("+JSON.stringify({edges:String(row.edgesReads??"none").slice(0,12),environment:String(environment).slice(0,12),root:row.root,dirty:wave.includes(name),returned:returned.has(name),dropped:dropped.has(name),carried:(carried??[]).includes(name),diag:[cold,repair,healed,resumed,before[name]?.edgesReads?.slice(0,8),previous?.slice(0,8),spec?.stubs?.[name]?.kind,spec?.stubs?.[name]?.tag,spec?.edgeStale?.includes(name),spec?.owners?.includes(name),(spec?.discover??[]).some(path=>String(path).startsWith(row.root)),(spec?.discover??[]).length,Object.keys(spec?.stubs??{}).length].join()})+")","GENERATION_INCOMPLETE");
}

/** 🪡️ Stamps the edges a build keeps: the `carried` owners (the compute proved their edges unchanged) get the digest of the components their edges read under the present environment (`component.stamp`). An owner whose edges still hold keeps its row untouched; changes `owners` in place. */
export function carryEdgeStampsV1({owners,carried=[],returned,component}){
 for(const name of carried)if(owners[name]&&!returned.has(name))owners[name]={...owners[name],...component.stamp(name,owners[name])};
}
