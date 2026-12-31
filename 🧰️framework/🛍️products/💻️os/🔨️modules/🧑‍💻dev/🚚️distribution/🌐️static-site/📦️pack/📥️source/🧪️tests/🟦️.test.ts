import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdtemp,mkdir,writeFile,rm} from "node:fs/promises";
import {join} from "node:path";
import {tmpdir} from "node:os";
import {createHash} from "node:crypto";
import cases from "./🔣️.json";
import {admitStaticSiteArtifactSourceV1} from "../🟦️.ts";

test("owned source admission rejects inventory and content drift",async()=>{const db=new Database(":memory:");try{for(const row of cases){const root=await mkdtemp(join(tmpdir(),"static-source-"));try{await mkdir(join(root,"assets"));await writeFile(join(root,".semio-artifact.json"),JSON.stringify({version:1,owner:row.mutation==="owner"?"foreign":"site",files:["assets/a.js","index.html"]}));await writeFile(join(root,"index.html"),"index");if(row.mutation!=="missing")await writeFile(join(root,"assets/a.js"),"one");if(row.mutation==="extra")await writeFile(join(root,"assets/extra"),"x");const accepted=db.query("SELECT ?1='none' AS accepted").get(row.mutation) as {accepted:number};expect(Boolean(accepted.accepted),row.name).toBe(row.accepted);const attempt=async()=>{const source=await admitStaticSiteArtifactSourceV1(root,"site",new AbortController().signal);if(row.mutation==="edited")await writeFile(join(root,"assets/a.js"),"two");await source.recheck();return source.paths;};if(row.accepted)expect(await attempt()).toEqual(["assets/a.js","index.html"]);else await expect(attempt()).rejects.toThrow();}finally{await rm(root,{recursive:true,force:true});}}}finally{db.close();}});

test("copied files must match the admitted path and bytes",async()=>{
 const root=await mkdtemp(join(tmpdir(),"static-source-"));
 try {
  const marker=JSON.stringify({version:1,owner:"site",files:["index.html"]});
  const digest=(text:string)=>createHash("sha256").update(text).digest("hex");
  await writeFile(join(root,".semio-artifact.json"),marker);
  await writeFile(join(root,"index.html"),"index");
  const source=await admitStaticSiteArtifactSourceV1(root,"site",new AbortController().signal);
  expect(()=>source.verify("index.html",digest("index"))).not.toThrow();
  expect(()=>source.verify("index.html",digest("other"))).toThrow("admitted input");
  expect(()=>source.verify("foreign.html",digest("index"))).toThrow("admitted input");
  expect(()=>source.verify(".semio-artifact.json",digest(marker))).toThrow("admitted input");
  await source.recheck();
  await writeFile(join(root,".semio-artifact.json"),marker.replace("site","other"));
  await expect(source.recheck()).rejects.toThrow("manifest changed");
 }finally{await rm(root,{recursive:true,force:true});}
});
