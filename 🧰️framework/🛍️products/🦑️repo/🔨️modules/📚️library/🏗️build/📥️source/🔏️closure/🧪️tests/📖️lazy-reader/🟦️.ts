/** 📖️ Contract: a door never holds the whole sealed snapshot. The snapshot is read once, in chunks, through a streamed split that equals the whole-buffer split (and an independent Python oracle) for every chunk size, then every payload is read from the open file when a module asks for it, checked against its row, and the bytes are the bytes of the same snapshot; a real loader run on a snapshot whose payloads are larger than its door keeps no memory in proportion to the snapshot.
 * @see ../../🍞️bun/🟦️.ts
 * @see ./🐍️.py */
import {expect,test} from "bun:test";
import {createHash,randomBytes} from "node:crypto";
import {closeSync,mkdtempSync,openSync,readSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {spawnSync} from "node:child_process";
import {fileURLToPath} from "node:url";
import {requireTestToolV1} from "../../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import {capturedFileReaderV1,splitCapturedSnapshotV1,streamCapturedSnapshotV1} from "../../🍞️bun/🟦️.ts";
import {capturedLoaderArgumentsV1} from "../../🍞️bun/🚚️launch/🟨️.mjs";
import {buildSourceClosureStreamLoaderV1} from "../../🟦️.ts";

const sha=(bytes:string|Buffer):string=>createHash("sha256").update(bytes).digest("hex");
const row=(path:string,payload:Buffer|string,imports:Record<string,string>={})=>({path,sha256:sha(typeof payload==="string"?Buffer.from(payload):payload),base64:Buffer.from(payload).toString("base64"),imports});
const snapshot=(files:ReturnType<typeof row>[],root="/w")=>JSON.stringify({version:1,root,entry:files[0]?.path??"a.ts",files});

const cases:Readonly<{name:string;text:string}>[]=[
 {name:"one small file",text:snapshot([row("a.ts","export const a=1;\n")])},
 {name:"three files with imports, an empty payload and a unicode path",text:snapshot([row("a.ts","import './b.ts';\n",{"./b.ts":"b.ts"}),row("b/ü🧬.ts",""),row("c.json",'{"x":"y"}')])},
 {name:"a decoy of the payload marker inside a path and an import specifier is no payload",text:snapshot([row('x,"base64":"y.ts',"abc",{'./z,"base64":"w':"z.ts"}),row("z.ts","zzz")])},
 {name:"a payload of 3 MB straddles every chunk size",text:snapshot([row("big.bin",randomBytes(3*1024*1024)),row("after.ts","tail")])},
 {name:"padding of one and two characters",text:snapshot([row("p1.bin",Buffer.from([1,2])),row("p2.bin",Buffer.from([1])),row("p0.bin",Buffer.from([1,2,3]))])},
 {name:"not canonical: the closing of a payload is not followed by imports",text:'{"version":1,"root":"/w","entry":"a.ts","files":[{"path":"a.ts","sha256":"x","base64":"QUJD","other":{}}]}'},
 {name:"not canonical: an unterminated payload",text:'{"version":1,"root":"/w","entry":"a.ts","files":[{"path":"a.ts","sha256":"x","base64":"QUJD'},
 {name:"not canonical: no payload at all",text:'{"version":1,"root":"/w","entry":"a.ts","files":[]}'},
];

const streamed=(text:string,chunk:number)=>{
 const bytes=Buffer.from(text,"utf8"),digest=createHash("sha256");
 const found=streamCapturedSnapshotV1(bytes.length,chunk,(buffer,length,position)=>bytes.copy(buffer,0,position,position+length),piece=>{digest.update(piece);});
 return{found,digest:digest.digest("hex")};
};

test("the streamed split equals the whole-buffer split for every chunk size, and the digest it feeds is the digest of the whole file",()=>{
 for(const item of cases){
  const bytes=Buffer.from(item.text,"utf8"),whole=splitCapturedSnapshotV1(bytes);
  for(const chunk of [1,2,3,5,13,64,4093,1<<20]){
   if(chunk<5&&bytes.length>200000)continue;
   const{found,digest}=streamed(item.text,chunk);
   expect(found===undefined,`${item.name} / chunk ${chunk}`).toBe(whole===undefined);
   if(found!==undefined)expect({text:found.text,spans:found.spans},`${item.name} / chunk ${chunk}`).toEqual({text:whole!.text,spans:whole!.spans});
   if(found!==undefined)expect(digest,`${item.name} / chunk ${chunk}`).toBe(sha(bytes));
  }
 }
});

test("the streamed split equals the independent Python oracle",()=>{
 const directory=mkdtempSync(join(tmpdir(),"lazy-reader-")),file=join(directory,"cases.json");
 try{
  writeFileSync(file,JSON.stringify(cases.map(item=>item.text)));
  const run=spawnSync(requireTestToolV1("python"),["-I",fileURLToPath(new URL("./🐍️.py",import.meta.url)),file],{encoding:"utf8",maxBuffer:1<<28});
  expect(run.status,run.stderr).toBe(0);
  const expected=JSON.parse(run.stdout) as ({text:string;spans:number[][]}|null)[];
  cases.forEach((item,index)=>{
   const{found}=streamed(item.text,4093);
   expect(found===undefined,item.name).toBe(expected[index]===null);
   if(found!==undefined)expect({text:found.text,spans:found.spans.map(span=>[...span])},item.name).toEqual(expected[index]);
  });
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("the file reader answers like the buffer it replaces, reads only what is asked, and refuses a span outside the file or a file shorter than its size",()=>{
 const directory=mkdtempSync(join(tmpdir(),"lazy-reader-")),file=join(directory,"s.bin"),content=Buffer.from("héllo wörld, snapshot bytes "+"x".repeat(5000),"utf8");
 try{
  writeFileSync(file,content);
  const descriptor=openSync(file,"r"),reads:number[]=[],read=(fd:number,buffer:Buffer,offset:number,length:number,position:number)=>{reads.push(length);return readSync(fd,buffer,offset,length,position);};
  try{
   const reader=capturedFileReaderV1(descriptor,content.length,read);
   expect(reader.length).toBe(content.length);
   expect(reader.toString("latin1",3,40)).toBe(content.toString("latin1",3,40));
   expect(reader.toString("utf8",0,13)).toBe(content.toString("utf8",0,13));
   expect(reader.at(2)).toBe(content.at(2));expect(reader.at(content.length-1)).toBe(content.at(-1));expect(reader.at(content.length)).toBeUndefined();expect(reader.at(-1)).toBeUndefined();
   expect(reads.reduce((sum,length)=>sum+length,0),"only the spans asked for were read").toBe(37+13+1+1);
   expect(()=>reader.toString("latin1",0,content.length+1)).toThrow(RangeError);
   expect(()=>reader.toString("latin1",5,2)).toThrow(RangeError);
   expect(()=>capturedFileReaderV1(descriptor,content.length+10,read).toString("latin1",content.length-2,content.length+8)).toThrow("shorter");
  }finally{closeSync(descriptor);}
 }finally{rmSync(directory,{recursive:true,force:true});}
});

const run=(fillerMegabytes:number,pretty=false)=>{
 const root="/tmp/semio-lazy-reader-root",files=[row("entry.ts",`import {helper} from "./helper.ts";\nexport async function runCapturedBuildSourceV1(args,proof){const m=process.memoryUsage();process.stdout.write(JSON.stringify({rss:m.rss,helper:helper(),snapshot:proof.sha256})+"\\n");}\n`,{"./helper.ts":"helper.ts"}),row("helper.ts","export const helper=()=>42;\n")];
 for(let index=0;index<fillerMegabytes;index++)files.push(row(`filler/f${index}.bin`,randomBytes(1024*1024)));
 files.sort((left,right)=>left.path<right.path?-1:1);
 const text=pretty?JSON.stringify({version:1,root,entry:"entry.ts",files},null,1):snapshot(files,root),directory=mkdtempSync(join(tmpdir(),"lazy-reader-")),file=join(directory,"s.json");
 try{
  writeFileSync(file,text);
  const descriptor=openSync(file,"r");
  try{
   const done=spawnSync(process.execPath,capturedLoaderArgumentsV1(buildSourceClosureStreamLoaderV1,[sha(text),"--semio-role=door"]),{stdio:["ignore","pipe","pipe",descriptor,"pipe"],encoding:"utf8"});
   expect(done.status,done.stderr).toBe(0);
   return{...JSON.parse(done.stdout.trim()) as {rss:number;helper:number;snapshot:string},snapshotMegabytes:text.length/1048576,digest:sha(text)};
  }finally{closeSync(descriptor);}
 }finally{rmSync(directory,{recursive:true,force:true});}
};

test("a real loader holds no memory in proportion to the snapshot: 48 MB of payloads cost less than a quarter of their size over a snapshot without them, and the module that was imported ran from the same digest",()=>{
 const small=run(0),large=run(48);
 expect(large.helper).toBe(42);
 expect(large.snapshot,"the proof names the digest of the snapshot that was read").toBe(large.digest);
 expect(large.snapshotMegabytes).toBeGreaterThan(60);
 const grown=(large.rss-small.rss)/1048576;
 expect(grown,`resident growth over the empty snapshot: ${grown.toFixed(1)} MB for a ${large.snapshotMegabytes.toFixed(0)} MB snapshot (before: the whole snapshot, about 1.0 times its size)`).toBeLessThan(large.snapshotMegabytes/4);
},120000);

test("a snapshot that is not exactly canonical is read the eager way and runs from the same digest",()=>{
 const result=run(1,true);
 expect(result.helper).toBe(42);
 expect(result.snapshot).toBe(result.digest);
});
