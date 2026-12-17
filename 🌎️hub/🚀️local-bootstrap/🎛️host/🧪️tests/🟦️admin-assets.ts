import {test,expect} from "bun:test";
import {mkdtemp,readdir,rm} from "node:fs/promises";
import {tmpdir} from "node:os";
import {join} from "node:path";
import fixture from "./🔣️admin-assets.json";
import {localHubAdminDirectoryV1,localHubAdminDefaultV1,provisionLocalHubAdminDirectoryV1} from "../🟦️.ts";

test("missing admin assets are replaced by an empty data-root directory only when needed",()=>{
 for(const row of fixture.cases)expect(localHubAdminDirectoryV1(row.environment,fixture.dataRoot,row.defaultPresent),row.name).toBe(row.expected===null?undefined:join(fixture.dataRoot,"admin-dist"));
 expect(localHubAdminDefaultV1("/w")).toBe(join("/w","🌎️hub/🔨️modules/🛡️admin/📦️packages/🟦️typescript/📤️dist"));
});
test("provisioning creates the directory a Hub readiness gate can see",async()=>{
 const root=await mkdtemp(join(tmpdir(),"adm-"));
 try{const env:Record<string,string|undefined>={};await provisionLocalHubAdminDirectoryV1(env,root,root);expect(env.OS_HUB_ADMIN_DIR).toBe(join(root,"admin-dist"));expect(await readdir(env.OS_HUB_ADMIN_DIR!)).toEqual([]);}finally{await rm(root,{recursive:true,force:true});}
});
