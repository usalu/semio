/** 🦊 Uses a bounded, isolated, explicitly created Gecko profile for focused measurement acceptance. */
import {firefox} from "playwright";
import {mkdtemp,rm} from "node:fs/promises";
import {join} from "node:path";

export async function launchGecko() {
  const profile=await mkdtemp(join(import.meta.dirname,"🗑️generated/gecko-measure-"));
  const context=await firefox.launchPersistentContext(profile,{
    timeout:10000,viewport:{width:1100,height:875},acceptDownloads:true,
  }).catch(async error=>{
    await rm(profile,{recursive:true,force:true});
    throw error;
  });
  return {newPage:()=>context.newPage(),close:async()=>{
    await context.close();
    await rm(profile,{recursive:true,force:true});
  }};
}
