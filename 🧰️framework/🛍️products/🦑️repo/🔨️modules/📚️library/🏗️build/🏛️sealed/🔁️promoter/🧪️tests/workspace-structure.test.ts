import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {captureNxAuthorizerSourcesV1,nxAuthorizerCapturedStructureV1} from "../../../../⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🟦️.ts";
import {sealedTreeOfCaptureV1} from "../../🟦️.ts";
import row from "./workspace-structure.json" with {type:"json"};

test("workspace-source capture supplies a real tree without an installed memo",async()=>{
 const root=mkdtempSync(join(tmpdir(),"semio-structure-")),db=new Database(":memory:");
 try{writeFileSync(join(root,row.entry),row.source);writeFileSync(join(root,"package.json"),JSON.stringify({name:"fixture",private:true,workspaces:[]}));const capture=await captureNxAuthorizerSourcesV1(root,row.entry,AbortSignal.timeout(60000),{installed:true,workspaceSources:true}),structure=nxAuthorizerCapturedStructureV1(capture),tree=sealedTreeOfCaptureV1(root,capture.manifest.sources,structure),oracle=db.query("select count(*) as count from (select ? as path)").get(row.directory) as {count:number};expect(structure?.directories.some(value=>value.path===row.directory)).toBe(true);expect(oracle.count).toBe(1);expect(tree).toBeDefined();expect(tree!.files.some(value=>value[0]===row.entry)).toBe(true);}finally{db.close();rmSync(root,{recursive:true,force:true});}
});
