import {test,expect} from "bun:test";
import {validJpegPng,publishJpegPng} from "./jpeg-png-evidence.mjs";
import {mkdtemp,mkdir,writeFile,rm,symlink} from "node:fs/promises";
import {join} from "node:path";
import {createHash} from "node:crypto";
const sha=(s:string)=>createHash("sha256").update(s).digest("hex");
const rows=()=>["en","de"].flatMap(l=>[{step:l+": DCT JPEG to PNG",pass:true,evidence:{phase:"complete",error:"",locale:l,kind:"visible",quietMs:3000,downloads:["page-1.png"],unsupportedNotices:[],filename:"page-1.png",fixture:{sha256:sha(l+"source"),pages:1,size:[200,160],jpeg:[40,40],filter:"DCTDecode",readers:["pypdf","pymupdf"]},png:{sha256:sha(l+"png"),size:[417,334],maxDiff:3,samples:4,reader:"pymupdf"},saved:{sha256:sha(l+"saved"),sourceSha256:sha(l+"source"),pixelsEqual:true,size:[200,160],readers:["pypdf","pymupdf"]}}},{step:l+" JPEG PNG: no console errors beyond known noise",pass:true,evidence:{faults:[],intended:[]}}]);
test("DCT, bounded pixel error, Save and clean console are required",()=>{expect(validJpegPng(rows())).toBe(true);for(const edit of [(r:any)=>r[0].evidence.fixture.filter="FlateDecode",(r:any)=>r[0].evidence.png.maxDiff=13,(r:any)=>r[0].evidence.saved.pixelsEqual=false,(r:any)=>r[2].evidence.saved.sourceSha256=sha("foreign"),(r:any)=>r[1].evidence.faults.push("error"),(r:any)=>r[2].evidence.locale="en"]){const r=rows();edit(r);expect(validJpegPng(r)).toBe(false)}});
test("physical artifacts and site seal are bound",async()=>{const root=await mkdtemp(join(import.meta.dir,"🗑️generated","jpeg-png-evidence-")),dir=join(root,"browser");await mkdir(dir);try{const report=rows();for(const l of ["en","de"]){for(const [name,bytes] of [["source.pdf",l+"source"],["saved.pdf",l+"saved"],["png",l+"png"]])await writeFile(join(dir,l+"-jpeg-png"+(name==="png"?".png":"-"+name)),bytes)}await writeFile(join(dir,"journey.json"),JSON.stringify(report));const id={sha256:"1".repeat(64),captureSha256:"2".repeat(64)},args={output:root,site:"candidate",code:0,expected:id,verify:async()=>id},target=join(dir,"de-jpeg-png.png");await rm(target);await symlink(join(dir,"en-jpeg-png.png"),target);expect((await publishJpegPng(args)).pass).toBe(false);await rm(join(root,"terminal.json"));await rm(target);await writeFile(target,"depng");expect((await publishJpegPng({...args,verify:async()=>({...id,captureSha256:"3".repeat(64)})})).pass).toBe(false);await rm(join(root,"terminal.json"));expect((await publishJpegPng(args)).pass).toBe(true)}finally{await rm(root,{recursive:true,force:true})}});

test("positive JPEG witness stays explicitly gated and out of optional index",async()=>{
 const {readFile}=await import("node:fs/promises");
 const source=await readFile(join(import.meta.dir,"jpeg-png-sealed.ts"),"utf8"),index=JSON.parse(await readFile(join(import.meta.dir,"optional-sealed-index.json"),"utf8"));
 expect(source).toContain('gate!=="--jpeg-decoder-mounted"&&gate!=="--offpage"');
 expect(index.cases.some((entry:any)=>entry.script==="jpeg-png-sealed.ts")).toBe(false);
});

test("off-page PNG requires real crop, retained DCT and no partial failure",async()=>{
 const {validJpegOffpage}=await import("./jpeg-png-evidence.mjs");
 const make=()=>["en","de"].flatMap(l=>[{step:l+": off-page DCT JPEG to PNG",pass:true,evidence:{phase:"complete",error:"",locale:l,kind:"offpage",filename:"page-1.png",quietMs:3000,downloads:["page-1.png"],unsupportedNotices:[],fixture:{sha256:sha(l+"source"),pages:1,size:[120,100],media:[200,160],crop:[0,60,120,160],jpeg:[40,40],filter:"DCTDecode",imageOffPage:true,readers:["pypdf","pymupdf"]},png:{sha256:sha(l+"png"),size:[250,209],maxDiff:3,samples:2,excluded:true,reader:"pymupdf"},saved:{sha256:sha(l+"saved"),sourceSha256:sha(l+"source"),pixelsEqual:true,size:[120,100],readers:["pypdf","pymupdf"]}}},{step:l+" off-page JPEG PNG: no console errors beyond known noise",pass:true,evidence:{faults:[],intended:[]}}]);
 expect(validJpegOffpage(make())).toBe(true);
 for(const edit of [(r:any)=>r[0].evidence.fixture.filter="FlateDecode",(r:any)=>r[0].evidence.fixture.imageOffPage=false,(r:any)=>r[0].evidence.png.excluded=false,(r:any)=>r[0].evidence.downloads.push("partial.png"),(r:any)=>r[0].evidence.unsupportedNotices.push("unsupported"),(r:any)=>r[0].evidence.saved.pixelsEqual=false,(r:any)=>r[2].evidence.fixture.crop=[0,0,120,100]]){const r=make();edit(r);expect(validJpegOffpage(r)).toBe(false)}
});
