import {test,expect} from "bun:test";
import {validTextOrder} from "./text-order-evidence.mjs";
const hash="a".repeat(64),pixels=["1","2","3"].map(x=>x.repeat(64)),pages=["CAFÉ ONE","","GRÖSSE THREE"],sizes=Array(3).fill([0,0,200,160]);
const pdf={sha256:hash,pages,pixels,sizes,readers:["pypdf","pymupdf"]};
const rows=()=>["en","de"].flatMap(locale=>[{step:locale+": text export page order",pass:true,evidence:{phase:"complete",error:"",locale,allName:"document.txt",selectedName:"document.txt",fixture:structuredClone(pdf),saved:structuredClone(pdf),all:{sha256:hash,mode:"all",hex:"434146c389204f4e450a0c0a0c4752c3965353452054485245450a",encoding:"UTF-8"},selected:{sha256:hash,mode:"selected",hex:"4752c3965353452054485245450a0c0a0c434146c389204f4e450a0c4752c3965353452054485245450a",encoding:"UTF-8"}}},{step:locale+" text page order: no console errors beyond known noise",pass:true,evidence:{faults:[],intended:[]}}]);
test("receipt refuses changed order, page, encoding, console and identity",()=>{expect(validTextOrder(rows())).toBe(true);for(const edit of [(r:any)=>r[0].evidence.selected.hex="434146c389204f4e450a0c0a0c4752c3965353452054485245450a",(r:any)=>r[0].evidence.saved.pixels[1]="4".repeat(64),(r:any)=>r[2].evidence.all.encoding="latin1",(r:any)=>r[0].evidence.locale="de",(r:any)=>r[1].evidence.faults.push("error"),(r:any)=>r[2].evidence.saved.sha256="x"]){const r=structuredClone(rows());edit(r);expect(validTextOrder(r)).toBe(false)}});

test("terminal checks physical text bytes, symlinks and site seal",async()=>{
 const {mkdtemp,mkdir,writeFile,rm,symlink}=await import("node:fs/promises"),{join}=await import("node:path"),{createHash}=await import("node:crypto");
 const {publishTextOrder}=await import("./text-order-evidence.mjs"),digest=(b:Uint8Array)=>createHash("sha256").update(b).digest("hex");
 const root=await mkdtemp(join(import.meta.dir,"🗑️generated","text-order-evidence-")),dir=join(root,"browser");await mkdir(dir);
 try{
  const report=rows();for(const [i,l] of ["en","de"].entries()){const e=report[2*i]!.evidence as any;
   for(const [suffix,bytes,key] of [["source.pdf",Buffer.from(l+"source"),"fixture"],["saved.pdf",Buffer.from(l+"saved"),"saved"],["all.txt",Buffer.from("CAFÉ ONE\n\f\n\fGRÖSSE THREE\n"),"all"],["selected.txt",Buffer.from("GRÖSSE THREE\n\f\n\fCAFÉ ONE\n\fGRÖSSE THREE\n"),"selected"]] as const){e[key].sha256=digest(bytes);await writeFile(join(dir,l+"-text-order-"+suffix),bytes)}
  }
  const id={sha256:"1".repeat(64),captureSha256:"2".repeat(64)},args={output:root,site:"candidate",code:0,expected:id,verify:async()=>id},target=join(dir,"de-text-order-selected.txt");
  await writeFile(join(dir,"journey.json"),JSON.stringify(report));await rm(target);await symlink(join(dir,"en-text-order-selected.txt"),target);
  expect((await publishTextOrder(args)).pass).toBe(false);await rm(join(root,"terminal.json"));await rm(target);
  const wrong=Buffer.from("wrong");await writeFile(target,wrong);(report[2]!.evidence as any).selected.sha256=digest(wrong);await writeFile(join(dir,"journey.json"),JSON.stringify(report));
  expect((await publishTextOrder(args)).pass).toBe(false);await rm(join(root,"terminal.json"));
  const valid=Buffer.from("GRÖSSE THREE\n\f\n\fCAFÉ ONE\n\fGRÖSSE THREE\n");await writeFile(target,valid);(report[2]!.evidence as any).selected.sha256=digest(valid);await writeFile(join(dir,"journey.json"),JSON.stringify(report));
  expect((await publishTextOrder({...args,verify:async()=>({...id,captureSha256:"3".repeat(64)})})).pass).toBe(false);await rm(join(root,"terminal.json"));expect((await publishTextOrder(args)).pass).toBe(true);
 }finally{await rm(root,{recursive:true,force:true})}
});
