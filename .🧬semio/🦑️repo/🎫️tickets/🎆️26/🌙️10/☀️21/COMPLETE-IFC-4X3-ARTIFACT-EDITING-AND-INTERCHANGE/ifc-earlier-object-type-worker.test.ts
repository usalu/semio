import { expect, test } from "bun:test";
import { readFile, writeFile } from "node:fs/promises";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import vectors from "./ifc-earlier-object-type-cases.json";
if (process.env.IFC_OBJECT_TYPE_PATCH === "1") {
  const { plugin } = await import("bun");
  const patch = await readFile(new URL("./ifc-earlier-object-type.patch", import.meta.url), "utf8");
  plugin({ name: "description-owner-ticket-patch", setup(build) {
    build.onLoad({ filter: /(?:name-owner|edition-worker)\.ts$/u }, async args => {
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
test("earlier edition ObjectType shares history, exports exactly and replays",async()=>{
 const messages:any[]=[];const global=globalThis as any,previous=global.postMessage;global.postMessage=(message:unknown)=>messages.push(message);
 try{
  await import(pathToFileURL(resolve(base,"edition-worker.ts")).href);
  async function send(data:any,kind:string){messages.length=0;await global.onmessage({data});const result=messages.find(x=>x.kind===kind);if(!result)throw Error("expected "+kind+" got "+messages.map(x=>x.kind).join(","));return result;}
  for(const row of vectors.fixtures){
   const source=await readFile(row.fixture,"utf8"),original=new Blob([source]),id=BigInt(row.entityId);
   const opened=await send({kind:"open",edition:row.edition,source:original,preview:true,replay:[]},"opened");
   const item=opened.preview.entities.find((x:any)=>x.id===id);expect(item.objectTypeEditable).toBe(true);
   if(row.edition==="IFC4"&&row.entityId==="30")expect(opened.preview.entities.find((x:any)=>x.id===3066n).objectTypeEditable).toBe(false);
   let revision=opened.state.revision;
   const refusal=await send({kind:"edit",revision,edit:{kind:"setObjectType",id,value:null}},"error");expect(refusal.message).toBeTruthy();
   const changed=await send({kind:"edit",revision,edit:{kind:"setObjectType",id,value:row.expectedObjectType}},"edited");
   expect(changed.change.field).toBe("objectType");
   const file=await send({kind:"export",revision:changed.state.revision},"exported"),actual=Buffer.from(await file.file.arrayBuffer());
   expect(actual).toEqual(Buffer.from(source.replace(row.beforeLine,row.afterLine)));
   if(row.entityId==="30"||row.entityId==="17")await writeFile(resolve(import.meta.dirname,"🗑️generated",`ifc-object-type-${row.edition}.ifc`),actual);
   const undo=await send({kind:"edit",revision:changed.state.revision,edit:{kind:"undo"}},"edited");expect(undo.change.value).toBe(null);
   expect(Buffer.from(await (await send({kind:"export",revision:undo.state.revision},"exported")).file.arrayBuffer())).toEqual(Buffer.from(source));
   const redo=await send({kind:"edit",revision:undo.state.revision,edit:{kind:"redo"}},"edited");expect(Buffer.from(await (await send({kind:"export",revision:redo.state.revision},"exported")).file.arrayBuffer())).toEqual(actual);
   const replay=await send({kind:"open",edition:row.edition,source:original,preview:true,replay:[{kind:"setObjectType",id,value:row.expectedObjectType}]},"opened");
   expect(replay.preview.entities.find((x:any)=>x.id===id).objectType).toBe(row.expectedObjectType);
   if(row.entityId==="30"||row.entityId==="17"){
    const fresh=await send({kind:"open",edition:row.edition,source:original,preview:true,replay:[]},"opened");
    let rev=fresh.state.revision;
    for(const bad of ["bad\ud800value", "x".repeat(32768), "'".repeat(16384), ...(row.edition==="IFC4"?["x".repeat(256)]:[])]){
     await send({kind:"edit",revision:rev,edit:{kind:"setObjectType",id,value:bad}},"error");
     expect(Buffer.from(await (await send({kind:"export",revision:rev},"exported")).file.arrayBuffer())).toEqual(Buffer.from(source));
    }
    const boundary="x".repeat(row.edition==="IFC4"?255:256);
    const accepted=await send({kind:"edit",revision:rev,edit:{kind:"setObjectType",id,value:boundary}},"edited");
    const clear=await send({kind:"edit",revision:accepted.state.revision,edit:{kind:"undo"}},"edited");rev=clear.state.revision;
    if(row.edition==="IFC2X3")for(const valid of ["x".repeat(32767),"'".repeat(16383)+"x"]){
     const atLimit=await send({kind:"edit",revision:rev,edit:{kind:"setObjectType",id,value:valid}},"edited");
     const restored=await send({kind:"edit",revision:atLimit.state.revision,edit:{kind:"undo"}},"edited");rev=restored.state.revision;expect(restored.state.canUndo).toBe(false);
    }
    const edits=[{kind:"set",id,value:"Renamed"},{kind:"setDescription",id,value:"Description"},{kind:"setObjectType",id,value:row.expectedObjectType}];
    for(const edit of edits){const result=await send({kind:"edit",revision:rev,edit},"edited");rev=result.state.revision;}
    const oldName=row.edition==="IFC4"?"NOTDEFINED":"Placed Wall";
    const fullLine=row.afterLine.replace("'"+oldName+"'","'Renamed'").replace("'Renamed',$,","'Renamed','Description',");
    expect(Buffer.from(await (await send({kind:"export",revision:rev},"exported")).file.arrayBuffer())).toEqual(Buffer.from(source.replace(row.beforeLine,fullLine)));
    for(let i=0;i<3;i++){const result=await send({kind:"edit",revision:rev,edit:{kind:"undo"}},"edited");rev=result.state.revision;}
    expect(Buffer.from(await (await send({kind:"export",revision:rev},"exported")).file.arrayBuffer())).toEqual(Buffer.from(source));
    for(let i=0;i<3;i++){const result=await send({kind:"edit",revision:rev,edit:{kind:"redo"}},"edited");rev=result.state.revision;}
    expect(Buffer.from(await (await send({kind:"export",revision:rev},"exported")).file.arrayBuffer())).toEqual(Buffer.from(source.replace(row.beforeLine,fullLine)));
    const restored=await send({kind:"open",edition:row.edition,source:original,preview:true,replay:edits},"opened");
    const selected=restored.preview.entities.find((x:any)=>x.id===id);expect([selected.name,selected.description,selected.objectType]).toEqual(["Renamed","Description",row.expectedObjectType]);
    const freshHeader=await send({kind:"open",edition:row.edition,source:original,preview:true,replay:[]},"opened");
    const header=await send({kind:"edit",revision:freshHeader.state.revision,edit:{kind:"setFileName",value:"header-only.ifc"}},"edited");
    await send({kind:"export",revision:header.state.revision},"exported");
    expect(messages.some(m=>m.kind==="progress"&&m.phase==="edition-source-plan")).toBe(false);
   }
  }
  for(const entry of [{edition:"IFC4",id:30n,row:vectors.fixtures.find(x=>x.edition==="IFC4"&&x.entityId==="30")!},{edition:"IFC2X3",id:44n,row:vectors.fixtures.find(x=>x.edition==="IFC2X3"&&x.entityId==="13")!}]){
   let source=await readFile(entry.row.fixture,"utf8");
   if(entry.edition==="IFC4")source=source.replace(entry.row.beforeLine,entry.row.afterLine.replace(".NOTDEFINED.",".USERDEFINED."));
   else {const line=source.split("\n").find(x=>x.startsWith("#44=IFCSLAB("))!;expect(line.endsWith(",$);" )).toBe(true);source=source.replace(line,line.slice(0,-3)+".USERDEFINED.);");}
   const original=new Blob([source]),opened=await send({kind:"open",edition:entry.edition,source:original,preview:true,replay:[]},"opened");
   await send({kind:"edit",revision:opened.state.revision,edit:{kind:"setObjectType",id:entry.id,value:null}},"error");
   expect(Buffer.from(await (await send({kind:"export",revision:opened.state.revision},"exported")).file.arrayBuffer())).toEqual(Buffer.from(source));
  }
 }finally{global.postMessage=previous;}
});

for(const row of vectors.fixtures.filter(row=>row.entityId==="30"||row.entityId==="17"))test(`${row.edition} ObjectType owner enforces declaration and clear guard`,async()=>{
 const standard=resolve(base,"../../../..");
 const suffix=row.edition==="IFC4"?"4️⃣4/🪆️subsets/✳️any":"🔖️2x3/🪆️subsets/🧱️base";
 const io=await import(pathToFileURL(resolve(standard,suffix,"🚪️io/🟦️.ts")).href);
 const module=await import(pathToFileURL(resolve(standard,suffix,"🚪️io",row.edition==="IFC4"?"name-owner.ts":"🪟️details/name-owner.ts")).href);
 const source=await readFile(row.fixture,"utf8"),model=row.edition==="IFC4"?io.decodeIfc4(source):io.decodeIfc2x3(source);
 const owner=row.edition==="IFC4"?new module.Ifc4NameOwner(model):new module.Ifc2x3NameOwner(model),id=BigInt(row.entityId),rev=owner.revision;
 expect(()=>owner.setObjectType(rev,id,null)).toThrow();expect(owner.revision).toBe(rev);
 if(row.edition==="IFC4")expect(()=>owner.setObjectType(rev,3066n,"unsupported")).toThrow();
 const valid="x".repeat(row.edition==="IFC4"?255:256);
 expect(owner.setObjectType(rev,id,valid)).toEqual({id,field:"objectType",value:valid});
 expect(()=>owner.setObjectType(rev,id,"stale")).toThrow();
 expect(owner.undo(owner.revision)).toEqual({id,field:"objectType",value:null});
 expect(owner.redo(owner.revision)).toEqual({id,field:"objectType",value:valid});
});
