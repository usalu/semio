import { expect, test } from "bun:test";
import { createHash } from "node:crypto";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
test("pinned settle accepts an exact terminal ACK beside a bigint patch receipt", async () => {
 const ticket=import.meta.dir, root=join(process.env.HOME!,".rb/pg/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime");
 const typed=join(root,"📬️typed-result/🟦️.ts"), settle=join(root,"🔁️turn-settle/🟦️.ts");
 const source=await Bun.file(new URL("./pinned-terminal-overlay-candidate.ts",import.meta.url)).text();
 const extract=(name:string)=>{const mark=`const ${name} = `+String.fromCharCode(96), from=source.indexOf(mark)+mark.length, to=source.indexOf(String.fromCharCode(96)+";",from);if(from<mark.length||to<from)throw Error("candidate comparator missing");return source.slice(from,to)};
 const old=extract("oldComparator"), next=extract("safeComparator"), original=await Bun.file(typed).text(), hash=(s:string)=>createHash("sha256").update(s).digest("hex");
 const before="1c96b5f5621460e6f43596a31c766aa60c0ab7928d62ad9a5ac45e0e0960a067", after="d201d4813807bce385db782721d08e4fe370a01473e60e9a5fbd5166000d8b34";
 expect([before,after]).toContain(hash(original));
 if(hash(original)===before && original.split(old).length!==2)throw Error("pinned comparator mismatch");
 const patched=hash(original)===after ? original : original.replace(old,next);
 expect(hash(patched)).toBe(after);
 const result=await Bun.build({entrypoints:[settle],target:"bun",format:"esm",define:{"import.meta.vitest":"false"},plugins:[{name:"in-memory-pinned-candidate",setup(build){build.onLoad({filter:/🟦️\.ts$/u},async(args)=>{if(args.path===typed)return {contents:patched,loader:"ts"};if(args.path===settle)return {contents:(await Bun.file(settle).text())+"\nexport { subscribeAcknowledgedImportTerminal } from \"../📬️typed-result/🟦️.ts\";\n",loader:"ts"};});}}]});
 if(!result.success)throw Error(result.logs.join(";"));
 const bundle=join(ticket,"🗑️generated/pinned-terminal-candidate/settle-test.mjs");await Bun.write(bundle,result.outputs[0]!);const api=await import(pathToFileURL(bundle).href+"?test=1");
 const receiver=12995,seen:unknown[]=[],off=api.subscribeAcknowledgedImportTerminal(receiver,(event:unknown)=>seen.push(event));
 try {
  const magic=new TextEncoder().encode("semio.typed-operation-page.v1\0"),bytes=new Uint8Array(magic.length+30),view=new DataView(bytes.buffer,magic.length);bytes.set(magic);view.setUint32(0,receiver,true);view.setBigUint64(4,64n,true);view.setBigUint64(12,1n,true);view.setUint32(20,3,true);view.setUint8(24,1);view.setUint8(25,10);
  const page={tag:"send-message",val:{target:{tag:"shell",val:String(receiver)},payload:Array.from(bytes)}}, idle={uiPatches:[],effects:[],status:{tag:"idle"},nextWake:null};let accepted=false,crossings=0;
  const activation={actorId:"pinned-import-bigint",assertActive(){},turn:async()=>{crossings++;return idle}};
  await api.settlePluginTurn(activation.actorId,{...idle,effects:[page]},"Interactive",new Set(),async()=>{if(accepted)return [];accepted=true;return [{kind:"patch-ack",payload:{revision:1n}}]},false,activation);
  expect(crossings).toBe(1);expect(seen).toEqual([{token:{receiver,operation:64n,generation:1n,sequence:3,attempt:1},lane:"terminal"}]);
 } finally {off()}
});
