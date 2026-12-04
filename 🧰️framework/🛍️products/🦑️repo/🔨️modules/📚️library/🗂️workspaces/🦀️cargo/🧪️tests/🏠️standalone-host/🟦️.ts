import {expect, test} from "bun:test";
import {parse} from "@iarna/toml";
import {mkdtempSync, rmSync, writeFileSync} from "node:fs";
import {join} from "node:path";
import {requireStandaloneCargoWorkspaceV1} from "../../🟦️.ts";
import cases from "../🧫️fixtures/standalone-host.json" with {type:"json"};

test("generated Cargo hosts require their selected standalone manifest",()=>{
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR!,"host-"));
 try{
  for(const row of cases){
   writeFileSync(join(root,"Cargo.toml"),row.manifest);
   const doc=parse(row.manifest),pkg=doc.package as {workspace?:string;metadata?:{semio?:{preparation?:unknown}}};
   expect(Boolean(doc.workspace&&Object.keys(doc.workspace).length===0&&!pkg.workspace&&!pkg.metadata?.semio?.preparation)).toBe(row.allowed);
   const check=()=>requireStandaloneCargoWorkspaceV1(root,["build","--manifest-path",join(root,"Cargo.toml")],root);
   if(row.allowed)expect(check).not.toThrow();else expect(check).toThrow();
  }
  expect(()=>requireStandaloneCargoWorkspaceV1(root,["build","--manifest-path","../Cargo.toml"],root)).toThrow();
 }finally{rmSync(root,{recursive:true,force:true});}
});
