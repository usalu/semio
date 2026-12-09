import {test,expect} from "bun:test";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import schema from "../🧬️schema/🔣️.json";
import fixture from "./🔣️isolated-sqlite.json";
import {isolatedLocalHubEnvironmentV1} from "../🟦️.ts";
import {runTrustedPublicationChild} from "../../../🏗️bootstrap/🧾️provenance/🚚️bootstrap-publication/📮️receipts-and-publication-child/🟦️.ts";
import {mkdir,mkdtemp,rm} from "node:fs/promises";
import {join} from "node:path";

test("isolated sqlite removes inherited external routes and preserves unrelated environment",()=>{
 expect(new Ajv().validate(schema.definitions.IsolatedBackend,fixture.backend)).toBe(true);
 const result=isolatedLocalHubEnvironmentV1(fixture.backend,fixture.inherited);expect(result).toEqual(fixture.expected);
 const db=new Database(":memory:"),row=db.query("SELECT ? = 'sqlite' AND ? = 'sqlite' AS isolated").get(result.OS_HUB_STORAGE_BACKEND,result.OS_HUB_DIRECTORY_BACKEND) as {isolated:number};expect(row.isolated).toBe(1);db.close();
 expect(()=>isolatedLocalHubEnvironmentV1("postgres",fixture.inherited)).toThrow();
});
test("the publication child receives the retained isolated Host environment",async()=>{
 const root=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!root||!root.includes("🗑️generated"))throw Error("Owned generated test artifact directory required");await mkdir(root,{recursive:true});const directory=await mkdtemp(join(root,"cad-env-"));
 try{const env=isolatedLocalHubEnvironmentV1(fixture.backend,{...process.env,...fixture.inherited});const child=await runTrustedPublicationChild(process.execPath,["-e","process.stdin.resume();process.stdin.on('end',()=>console.log(JSON.stringify({storage:process.env.OS_HUB_STORAGE_BACKEND,directory:process.env.OS_HUB_DIRECTORY_BACKEND,url:process.env.OS_HUB_DATABASE_URL??null,data:process.env.OS_HUB_DATA})))"],Buffer.from("{}\n"),directory,directory,{cancelled:()=>false,remainingMs:()=>10000},env);expect(child.status).toBe(0);expect(JSON.parse(child.bytes.toString())).toEqual({storage:"sqlite",directory:"sqlite",url:null,data:directory});}finally{await rm(directory,{recursive:true,force:true});}
});
