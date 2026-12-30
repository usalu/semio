import {expect,test} from "bun:test";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {readFile} from "node:fs/promises";
if (process.env.IFC_EDITION_PROBE_PATCH === "1") {
  const { plugin } = await import("bun");
  const patch = await readFile(new URL(process.env.IFC_EDITION_PROBE_PATCH_FILE ?? "./ifc-edition-probe.patch", import.meta.url), "utf8");
  plugin({ name: "description-owner-ticket-patch", setup(build) {
    build.onLoad({ filter: /(?:edition|edition-worker)\.ts$/u }, async args => {
      const marker = `--- a/${args.path.replace(process.cwd() + "/", "")}\n`;
      const start = patch.indexOf(marker);
      if (start < 0) return undefined;
      const end = patch.indexOf("\n--- a/", start + marker.length);
      const chunk = patch.slice(start, end < 0 ? undefined : end + 1).split("\n");
      const source = (await readFile(args.path, "utf8")).split("\n");
      const out: string[] = []; let cursor = 0, index = 2;
      while (index < chunk.length && chunk[index]) {
        const match = /^@@ -(\d+)(?:,\d+)? \+\d+(?:,\d+)? @@/u.exec(chunk[index++]!);
        if (!match) throw Error("bad owner patch hunk");
        const at = Number(match[1]) - 1;
        out.push(...source.slice(cursor, at)); cursor = at;
        while (index < chunk.length && !chunk[index]!.startsWith("@@ ")) {
          const line = chunk[index++]!;
          if (!line && index === chunk.length) break;
          const tag = line[0], body = line.slice(1);
          if (tag === " " || tag === "-") {
            if (source[cursor++] !== body) throw Error("owner patch preimage mismatch");
          }
          if (tag === " " || tag === "+") out.push(body);
          if (tag !== " " && tag !== "-" && tag !== "+") throw Error("bad owner patch line");
        }
      }
      out.push(...source.slice(cursor));
      return { contents: out.join("\n"), loader: "ts" };
    });
  }});
}

const base=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
test("edition worker detects source and preserves encoding failures",async()=>{
 const messages:any[]=[],global=globalThis as any,previous=global.postMessage;global.postMessage=(message:unknown)=>messages.push(message);
 try{
  const edition=await import(pathToFileURL(resolve(base,"edition.ts")).href);await import(pathToFileURL(resolve(base,"edition-worker.ts")).href);
  for(const name of ["IFC4","IFC2X3","IFC4X3_ADD2"]){
   const source=edition.createBlankIfc(name,new Date("2026-01-01T00:00:00Z")).replace("HEADER;","HEADER;/*"+"x".repeat(900000)+"*/");messages.length=0;
   await global.onmessage({data:{kind:"detect",source:new Blob([source])}});
   expect(messages.find(x=>x.kind==="detected")?.edition).toBe(name);expect(messages.some(x=>x.kind==="progress"&&x.phase==="edition-detect")).toBe(true);expect(messages.some(x=>x.kind==="progress"&&x.phase==="edition-header")).toBe(true);
  }
  const bad=new Blob([Uint8Array.from([73,83,79,255])]);messages.length=0;await global.onmessage({data:{kind:"detect",source:bad}});expect(messages.find(x=>x.kind==="detect-error")?.reason).toBe("encoding");
  const valid=edition.createBlankIfc("IFC4",new Date("2026-01-01T00:00:00Z"));
  const failures=[[valid.replace("HEADER;","HEADER;/*"),"malformed"],[valid.replace("('IFC4')","('IFC4','IFC2X3')"),"unsupported"],[valid.replace("HEADER;","HEADER;/*"+"x".repeat(1000100)+"*/"),"work-limit"]];
  for(const [text,reason] of failures){messages.length=0;await global.onmessage({data:{kind:"detect",source:new Blob([text])}});const result=messages.find(x=>x.kind==="detect-error");expect(result?.reason).toBe(reason);expect(typeof result?.detail).toBe("string");}
 }finally{global.postMessage=previous;}
});

test("disposable detection owner forwards progress and cancels",async()=>{
 const global=globalThis as any,previousWorker=global.Worker,previousPost=global.postMessage;
 const edition=await import(pathToFileURL(resolve(base,"edition.ts")).href);await import(pathToFileURL(resolve(base,"edition-worker.ts")).href);
 const handler=global.onmessage as (event:{data:unknown})=>Promise<void>;
 let active:any,terminated=0;
 const requests:Promise<void>[]=[];
 const settle=async()=>{
  let timer:ReturnType<typeof setTimeout>|undefined;
  try {
   await Promise.race([Promise.all(requests),new Promise<never>((_,reject)=>{timer=setTimeout(()=>reject(Error("simulated worker did not settle")),10000);})]);
   await Promise.resolve();
  } finally {if(timer)clearTimeout(timer);}
 };
 class WorkerStub {
  onmessage:any=null;onerror:any=null;onmessageerror:any=null;closed=false;
  constructor(){active=this;}
  postMessage(data:any){
   const request=Promise.resolve().then(async()=>{if(!this.closed)await handler({data});});
   requests.push(request);
  }
  terminate(){if(!this.closed){this.closed=true;terminated++;}}
 }
 global.Worker=WorkerStub;global.postMessage=(data:unknown)=>{const target=active;queueMicrotask(()=>{if(!target.closed)target.onmessage?.({data});});};
 try{
  const source=edition.createBlankIfc("IFC4",new Date("2026-01-01T00:00:00Z"));
  expect(await edition.detectIfcEditionAsync(new Blob([source]),{})).toBe("IFC4");expect(terminated).toBe(1);
  const huge=source.replace("HEADER;","HEADER;/*"+"x".repeat(900000)+"*/"),controller=new AbortController();let events=0;
  await expect(edition.detectIfcEditionAsync(new Blob([huge]),{signal:controller.signal,progress:()=>{events++;controller.abort(new DOMException("cancel","AbortError"));}})).rejects.toMatchObject({name:"AbortError"});
  expect(events).toBe(1);expect(terminated).toBe(2);
  await settle();
  expect(await edition.detectIfcEditionAsync(new Blob([source]),{})).toBe("IFC4");
  expect(terminated).toBe(3);
 }finally{
  try{await settle();}finally{global.Worker=previousWorker;global.postMessage=previousPost;}
 }
});
