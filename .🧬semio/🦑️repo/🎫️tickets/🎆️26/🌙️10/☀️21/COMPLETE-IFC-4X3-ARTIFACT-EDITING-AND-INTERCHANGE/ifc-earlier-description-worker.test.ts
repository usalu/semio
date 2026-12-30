import { expect, test } from "bun:test";
import { readFile, writeFile } from "node:fs/promises";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import vectors from "./ifc-earlier-description-cases.json";
import lengths from "./ifc-earlier-description-length-cases.json";
if (process.env.IFC_DESCRIPTION_OWNER_PATCH === "1") {
  const { plugin } = await import("bun");
  let patch = (await Promise.all(["./ifc-earlier-description-owner.patch", "./ifc-earlier-description-worker.patch"].map(path => readFile(new URL(path, import.meta.url), "utf8")))).join("");
  if (process.env.IFC_DESCRIPTION_REMOVE_FAST_PATH === "1") {
    const line = "+  if (!names.size && !descriptions.size) return slots;\n";
    if (!patch.includes(line)) throw Error("missing fast-path anchor");
    patch = patch.replace(line, "");
  }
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
test("real edition worker Description export and replay",async()=>{
 const messages:any[]=[];
 const global=globalThis as any, previous=global.postMessage;
 global.postMessage=(message:unknown)=>messages.push(message);
 try {
  await import(pathToFileURL(resolve(base,"edition-worker.ts")).href);
  async function send(data:any,kind:string){messages.length=0;await global.onmessage({data});const result=messages.find(x=>x.kind===kind);if(!result)throw Error(messages.map(x=>x.kind).join(","));return result;}
  for(const row of vectors.cases){
   const source=await readFile(row.fixture,"utf8"),original=new Blob([source]);
   const opened=await send({kind:"open",edition:row.edition,source:original,preview:true,replay:[]},"opened");
   const item=opened.preview.entities.find((x:any)=>x.id===BigInt(row.entityId));
   expect(item.descriptionEditable).toBe(true);
   let revision=opened.state.revision;
   for(const tooLarge of [...lengths.cases.filter(c=>!c.accept).map(c=>c.character.repeat(c.repeat)+c.suffix),"bad\ud800value"]){
    const failure=await send({kind:"edit",revision,edit:{kind:"setDescription",id:BigInt(row.entityId),value:tooLarge}},"error");
    expect(failure.message).toBeTruthy();
    expect(Buffer.from(await (await send({kind:"export",revision},"exported")).file.arrayBuffer())).toEqual(Buffer.from(source));
   }
   for(const atLimit of lengths.cases.filter(c=>c.accept).map(c=>c.character.repeat(c.repeat)+c.suffix)){
    const accepted=await send({kind:"edit",revision,edit:{kind:"setDescription",id:BigInt(row.entityId),value:atLimit}},"edited");
    const undone=await send({kind:"edit",revision:accepted.state.revision,edit:{kind:"undo"}},"edited");
    revision=undone.state.revision;
    expect(undone.state.canUndo).toBe(false);
   }
   const changed=await send({kind:"edit",revision,edit:{kind:"setDescription",id:BigInt(row.entityId),value:row.after}},"edited");
   expect(changed.change.field).toBe("description");
   const file=await send({kind:"export",revision:changed.state.revision},"exported");
   const actual=Buffer.from(await file.file.arrayBuffer());
   expect(actual).toEqual(Buffer.from(source.replace(row.beforeLine,row.afterLine)));
   await writeFile(resolve(import.meta.dirname,"🗑️generated",`ifc-description-${row.edition}.ifc`),actual);
   const undo=await send({kind:"edit",revision:changed.state.revision,edit:{kind:"undo"}},"edited");
   expect(Buffer.from(await (await send({kind:"export",revision:undo.state.revision},"exported")).file.arrayBuffer())).toEqual(Buffer.from(source));
   const redo=await send({kind:"edit",revision:undo.state.revision,edit:{kind:"redo"}},"edited");
   expect(Buffer.from(await (await send({kind:"export",revision:redo.state.revision},"exported")).file.arrayBuffer())).toEqual(actual);
   const renamed=await send({kind:"edit",revision:redo.state.revision,edit:{kind:"set",id:BigInt(row.entityId),value:"New name"}},"edited");
   const oldName=row.edition==="IFC4"?"NOTDEFINED":"Placed Wall";
   const both=source.replace(row.beforeLine,row.afterLine.replace("'"+oldName+"'","'New name'"));
   expect(Buffer.from(await (await send({kind:"export",revision:renamed.state.revision},"exported")).file.arrayBuffer())).toEqual(Buffer.from(both));
   const undoName=await send({kind:"edit",revision:renamed.state.revision,edit:{kind:"undo"}},"edited");
   expect(Buffer.from(await (await send({kind:"export",revision:undoName.state.revision},"exported")).file.arrayBuffer())).toEqual(actual);
   const reopened=await send({kind:"open",edition:row.edition,source:original,preview:true,replay:[{kind:"setDescription",id:BigInt(row.entityId),value:row.after}]},"opened");
   expect(reopened.preview.entities.find((x:any)=>x.id===BigInt(row.entityId)).description).toBe(row.after);
   const fresh=await send({kind:"open",edition:row.edition,source:original,preview:true,replay:[]},"opened");
   const header=await send({kind:"edit",revision:fresh.state.revision,edit:{kind:"setFileName",value:"header-only.ifc"}},"edited");
   const headerFile=await send({kind:"export",revision:header.state.revision},"exported");
   expect(messages.some(m=>m.kind==="progress"&&m.phase==="edition-source-plan")).toBe(false);
   expect(await headerFile.file.text()).toContain("'header-only.ifc'");
  }
 } finally {global.postMessage=previous;}
});
