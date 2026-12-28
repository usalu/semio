const B=process.cwd()+"/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/";
const J=await import(B+"🏡️resident/📜️journal/🟦️.ts"),C=await import(process.cwd()+"/🧰️framework/🔨️modules/📁️filesystem/🧾️observation/📜️changes/🟦️.ts");
const {readFileSync}=await import("node:fs"),src=readFileSync(B+"🏡️resident/📜️journal/🟦️.ts","utf8");
console.log(src.match(/export (?:const|function) \w*[Dd]irectory\w*[^\n]{0,300}/gu));
const name=Object.keys(J).find(k=>/directory/i.test(k)&&/journal/i.test(k));console.log(Object.keys(J));
if(name){const d=(J as any)[name](process.cwd(),process.env);console.log(d);const s=C.readChangeStateV1(d);console.log(JSON.stringify(s)?.slice(0,600),"heartbeat age",C.changeHeartbeatAgeV1(d));
const h=()=>C.changeHeadV1(d,s!.epoch,65536);const a=h();await Bun.sleep(8000);console.log("head",a,"->",h());
const r=C.readChangeRecordsAfterV1(d,s!.epoch,h()!-3);console.log(JSON.stringify(r).slice(0,900));}
process.exit(0);
