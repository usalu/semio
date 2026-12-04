import { expect, test } from "bun:test";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { resolve, join } from "node:path";
const base = resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build");
const deriver = await import(join(base,"🕸️graph/📥️inference/🔎️owner-discovery/🏭️farm/👷️deriver/🟨️.mjs"));
const admission = await import(join(base,"🕸️graph/🚪️admission/🟦️.ts"));
const registryApi = await import(join(base,"🕸️graph/🧾️registry-reads/🟨️.mjs"));
const authority = await import(join(base,"🕸️graph/🔐️authority/🟦️.ts"));
const storage = await import(join(base,"📥️inputs/💾️storage/🟨️.mjs"));
const generated = resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/SOURCING-END-TO-END/🗑️generated");
test("minimal authored owner is a negative custody control for the real heavy deriver", async () => {
  const lab = await mkdtemp(join(generated,"owner-"));
  const root = join(lab,"workspace"), stage1 = join(lab,"stage1"), stage2 = join(lab,"stage2");
  try {
    await mkdir(join(root,"app","src"),{recursive:true});
    await mkdir(stage1); await mkdir(stage2);
    const registry = {version:1,owners:[{name:"fixture",root:"app",manifest:"app/📋️project.json",packages:[]}],catalogProviders:[]};
    await writeFile(join(root,"📋️build-owners.json"),JSON.stringify(registry));
    await writeFile(join(root,"app/📋️project.json"),JSON.stringify({name:"fixture",targets:{build:{executor:"repo:script",cache:false,inputs:["{workspaceRoot}/app/data.txt"],options:{command:"repo ./📜️script.ts test",cwd:"app"},metadata:{semio:{execution:{version:1,kind:"source"}}}}}}));
    await writeFile(join(root,"app/📜️script.ts"),"export const value = 1;\n");
    await writeFile(join(root,"app/data.txt"),"fixture\n");
    const request = { owner:"fixture", targets:["build"], inputs:[], selection:{kind:"all"}, registryDigest:registryApi.ownerRegistryDigestV1(admission.readBuildOwnerRegistryV1(registry)), format:authority.loadedGraphAdmissionFormatV1, epoch:"one" };
    const run = await deriver.openDeriverV1(root);
    const bare = await run({path:JSON.stringify(request)});
    const first = await storage.withBuildGraphStagingV1({root:stage1},()=>run({path:JSON.stringify({...request,epoch:"two"})}));
    const second = await storage.withBuildGraphStagingV1({root:stage2},()=>run({path:JSON.stringify({...request,epoch:"three"})}));
    expect(bare.fact.facts).toEqual(first.fact.facts);
    expect(bare.fact.rows.map((row:unknown)=>JSON.stringify(row)).sort()).toEqual(first.fact.rows.map((row:unknown)=>JSON.stringify(row)).sort());
    expect(first.fact.facts).toEqual(second.fact.facts);
    expect(first.fact.rows.map((row:unknown)=>JSON.stringify(row)).sort()).toEqual(second.fact.rows.map((row:unknown)=>JSON.stringify(row)).sort());
  } finally { await rm(lab,{recursive:true,force:true}); }
}, 30000);
