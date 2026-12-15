import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdirSync,mkdtempSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {captureNxAuthorizerSourcesV1,nxAuthorizerCapturedImportsV1} from "../../🟦️.ts";

test("held workspace export uses the cut member despite a live workspace symlink",async()=>{
 const output=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!output)throw Error("Ticket fixture root required");const box=mkdtempSync(join(output,"ws-")),cut=join(box,"cut"),live=join(box,"live");
 try{
  for(const root of [cut,live]){mkdirSync(join(root,"packages/local"),{recursive:true});writeFileSync(join(root,"package.json"),JSON.stringify({workspaces:["packages/local"]}));writeFileSync(join(root,"packages/local/package.json"),JSON.stringify({name:"@fixture/local",private:true,exports:{"./api":"./api.js"}}));writeFileSync(join(root,"packages/local/api.js"),root===cut?"export const value='cut';":"export const value='live';");}
  mkdirSync(join(cut,"node_modules/@fixture"),{recursive:true});mkdirSync(join(cut,"node_modules/external-fixture"),{recursive:true});writeFileSync(join(cut,"node_modules/external-fixture/package.json"),JSON.stringify({name:"external-fixture",version:"1.2.3",exports:"./index.js"}));writeFileSync(join(cut,"node_modules/external-fixture/index.js"),"export const external=1;");symlinkSync(join(live,"packages/local"),join(cut,"node_modules/@fixture/local"),process.platform==="win32"?"junction":"dir");writeFileSync(join(cut,"entry.js"),'import {value} from "@fixture/local/api"; import {external} from "external-fixture"; console.log(value,external);');
  const capture=await captureNxAuthorizerSourcesV1(cut,"entry.js",new AbortController().signal,{installed:true,workspaceSources:true}),map=nxAuthorizerCapturedImportsV1(cut,capture);
  expect(map.get("entry.js")?.["@fixture/local/api"]).toBe("packages/local/api.js");expect(capture.manifest.sources.some(row=>row.path==="packages/local/api.js")).toBe(true);expect(map.get("entry.js")?.["external-fixture"]).toBe("installed:external-fixture@1.2.3");const db=new Database(":memory:");try{expect(db.query("select ?1=?2 as equal").get(map.get("entry.js")?.["@fixture/local/api"] as string,"packages/local/api.js")).toEqual({equal:1});}finally{db.close();}
  writeFileSync(join(cut,"packages/local/package.json"),JSON.stringify({name:"@fixture/local",private:true,exports:{"./api":"../escape.js"}}));
  await expect(captureNxAuthorizerSourcesV1(cut,"entry.js",new AbortController().signal,{installed:true,workspaceSources:true} as never)).rejects.toThrow();
 }finally{rmSync(box,{recursive:true,force:true});}
});
