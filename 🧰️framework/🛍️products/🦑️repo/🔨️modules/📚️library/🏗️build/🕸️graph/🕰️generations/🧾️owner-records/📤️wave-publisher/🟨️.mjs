import{environmentDigestV1,environmentPartsV1}from"../../🌍️environment/🟨️.mjs";
import{indexEnvironmentV1}from"../../🧩️environment-components/🟨️.mjs";
import{publishOwnerRowsV1}from"../🟨️.mjs";
import{ownerTableOfManifestV1}from"../🪞️reader/🟨️.mjs";

/** 📤️ The publisher of one build wave: after the wave's rows are journaled (and before a manifest is sealed) the owners the wave returned get their records, so a read that is cut off, restarted or never sealed still leaves every finished owner published. The environment is rebuilt from the stored parts plus the owner table of the rows and used only when it digests to the wave's environment digest; a failure is told and never fails the build. `implementationOf(row)` gives the implementation id of a row (one id for the whole library, or per language by the components). */
export function createWaveRecordPublisherV1({records,implementationOf,now=Date.now,by,say}){
 return async function publishWave({owners,names,env,signal}){
  try{
   if(!env?.parts)return{published:0,skipped:names.size??names.length,reason:"parts"};
   const parts=environmentPartsV1({...env.parts,owners:ownerTableOfManifestV1({owners})});
   if(environmentDigestV1(parts)!==env.digest)return{published:0,skipped:names.size??names.length,reason:"environment"};
   const index=indexEnvironmentV1(parts),groups=new Map();
   for(const name of names){const row=owners[name];if(!row)continue;const id=implementationOf(row),group=groups.get(id)??groups.set(id,{}).get(id);group[name]=row;}
   let published=0,skipped=0;
   for(const[implementation,group]of groups){
    const result=await publishOwnerRowsV1({owners:group,index,implementation,store:records,at:now(),by,signal});
    published+=result.published;skipped+=result.skipped;
   }
   return{published,skipped};
  }catch(error){
   if(signal?.aborted)return{published:0,skipped:0,reason:"cancelled"};
   say?.("failed",{name:"wave",reason:String(error?.message??error)});
   return{published:0,skipped:0,reason:"failed"};
  }
 };
}
