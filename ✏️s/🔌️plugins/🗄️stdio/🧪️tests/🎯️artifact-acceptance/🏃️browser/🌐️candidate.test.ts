import { expect,test } from "bun:test";
import { mkdir,mkdtemp,readdir,rm,writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { SITE_MANIFEST } from "../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📤️publication/🟦️.ts";
import { parseJourneySiteV1,withReceiptSiteV1 } from "./🌐️candidate.ts";
import fixture from "../🧫️fixtures/🌐️candidate.json";

const digest=(bytes:string)=>new Bun.SHA256().update(bytes).digest("hex");
test("a native journey serves exactly the receipt's candidate bytes",async()=>{
 const root=await mkdtemp(join(tmpdir(),"semio-ifc-site-")),candidate=join(root,"candidate"),scratch=join(root,"scratch");
 try{
  await mkdir(candidate);await mkdir(scratch);
  const files=Object.entries(fixture.files).map(([path,body])=>({path,bytes:Buffer.byteLength(body),sha256:digest(body)}));
  for (const [file,body] of Object.entries({...fixture.files,...fixture.unlisted}))await writeFile(join(candidate,file),body);
  const receipt=JSON.stringify({version:1,files});
  await writeFile(join(candidate,SITE_MANIFEST),receipt);
  const signal=new AbortController().signal;
  await withReceiptSiteV1(candidate,digest(receipt),scratch,signal,async origin=>{
   expect(new URL(origin).hostname).toBe("127.0.0.1");
   for(const row of fixture.requests){
    const response=await fetch(new URL(row.path,origin));
    expect(response.status,row.path).toBe(row.status);
    expect(await response.text(),row.path).toBe(fixture.files[row.file as keyof typeof fixture.files]);
   }
  });
  expect(await readdir(scratch)).toEqual([]);
  const overlong=join(scratch,"a".repeat(240));
  await expect(withReceiptSiteV1(candidate,digest(receipt),overlong,signal,async()=>{})).rejects.toThrow("256 UTF-16 code units");
  await expect(withReceiptSiteV1(candidate,digest(receipt),scratch,AbortSignal.abort(),async()=>{})).rejects.toThrow();
  expect(await readdir(scratch)).toEqual([]);
  await writeFile(join(candidate,"asset.js"),"different");
  let exposed=false;
  await expect(withReceiptSiteV1(candidate,digest(receipt),scratch,signal,async()=>{exposed=true;})).rejects.toThrow("digest changed");
  expect(exposed).toBe(false);
  expect(await readdir(scratch)).toEqual([]);
 }finally{await rm(root,{recursive:true,force:true});}
});

test("a release journey requires an exact candidate receipt without a parallel server",()=>{
 const sha=digest("candidate");
 expect(parseJourneySiteV1(["--serve","http://127.0.0.1:8080"])).toEqual({mode:"serve",serveUrl:"http://127.0.0.1:8080"});
 expect(parseJourneySiteV1(["--candidate","site","--receipt-sha256",sha])).toEqual({mode:"candidate",candidate:"site",receiptSha256:sha});
 for(const args of [[],["--candidate","site"],["--candidate","--receipt-sha256",sha],["--candidate","site","--receipt-sha256","bad"],["--candidate","site","--receipt-sha256",sha,"--serve","url"],["--candidate","site","--candidate","other","--receipt-sha256",sha]])expect(()=>parseJourneySiteV1(args)).toThrow();
});
