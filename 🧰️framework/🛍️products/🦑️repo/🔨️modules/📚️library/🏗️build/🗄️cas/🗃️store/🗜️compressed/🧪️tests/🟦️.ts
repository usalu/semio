import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {createHash} from "node:crypto";
import {existsSync,mkdirSync,mkdtempSync,readdirSync,readFileSync,rmSync,statSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {createCompressedCasTargetsV1,createPlainCasTargetsV1,type CasTargetV1,type CasTargetsV1} from "../🟦️.ts";
import {casPieceEncoderV1,createCasPiecePoolV1} from "../🍎️pieces.ts";
import vectors from "./🔣️.json" with {type:"json"};

const base=process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir();mkdirSync(base,{recursive:true});
const root=mkdtempSync(join(base,"cas-compressed-")),said:string[]=[],mac=process.platform==="darwin";
const targets=await createCompressedCasTargetsV1({root,say:line=>said.push(line)});
afterAll(async()=>{await targets.close();rmSync(root,{recursive:true,force:true});});
const sha=(bytes:Uint8Array):string=>createHash("sha256").update(bytes).digest("hex");
function bytesOf(kind:string,length:number):Uint8Array{
 const noise=(size:number):Buffer=>{const parts:Buffer[]=[];let link=Buffer.from("semio-compressed");for(let at=0;at<size;at+=32){link=createHash("sha256").update(link).digest();parts.push(link);}return Buffer.concat(parts).subarray(0,size);};
 if(kind==="noise")return noise(length);
 const text=Buffer.alloc(kind==="mixed"?Math.min(length,70000):length,"_ZN5semio9framework5value17h0123456789abcdefE\0");
 return kind==="mixed"?Buffer.concat([text,noise(length-text.length)]):text;
}
async function put(all:CasTargetsV1,path:string,content:Uint8Array,chunk:number,size:number|null=content.length):Promise<string>{
 const target=await all.open(path,size??undefined);
 try{for(let at=0;at<content.length;at+=chunk)await target.write(content.subarray(at,at+chunk));return await target.close(()=>sha(content));}
 catch(error){await target.discard();throw error;}
}

test("the volume of the test holds compressed files on macOS, and elsewhere one line says that it does not",()=>{
 expect(said.length).toBe(mac?0:1);if(!mac)expect(said[0]).toContain(" / ");
 expect(readdirSync(join(root,"v1","t")).filter(name=>name.startsWith("compressed-"))).toEqual([]);
});

test.if(mac)("every file has the content, the size and the form of its case, as an independent reader of the form finds",async()=>{
 const paths:string[]=[];
 for(const [index,row] of vectors.cases.entries()){
  const path=join(root,"file"+index),content=bytesOf(row.kind,row.bytes);paths.push(path);
  expect([row.id,await put(targets,path,content,row.chunk,row.unannounced===true?null:content.length)]).toEqual([row.id,row.form]);
  expect([row.id,statSync(path).size,sha(readFileSync(path))]).toEqual([row.id,row.bytes,sha(content)]);
 }
 const run=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py")],{input:JSON.stringify(paths),encoding:"utf8"});expect(run.stderr).toBe("");
 for(const [index,found] of (JSON.parse(run.stdout) as {form:string;sha256:string;bytes:number;flag:boolean;held:number}[]).entries()){
  const row=vectors.cases[index]!;expect([row.id,found.form,found.sha256,found.bytes,found.flag]).toEqual([row.id,row.form,sha(bytesOf(row.kind,row.bytes)),row.bytes,row.form==="compressed"]);
  if(row.form==="compressed"&&row.kind==="repeat"&&row.bytes>500000)expect(found.held).toBeLessThan(row.bytes/5);
 }
},60000);

test.if(mac)("a file compressed by the system's own tool and one of ours hold the same content for `cmp`",async()=>{
 const plain=join(root,"plain"),ours=join(root,"ours"),theirs=join(root,"theirs"),content=bytesOf("mixed",700000);
 await put(createPlainCasTargetsV1(),plain,content,50000);await put(targets,ours,content,50000);
 expect(spawnSync("/usr/bin/ditto",["--noclone","--hfsCompression",plain,theirs]).status).toBe(0);
 for(const other of [plain,theirs])expect(spawnSync("/usr/bin/cmp",[ours,other]).status).toBe(0);
});

test("too much, too little and other content never become a file, whatever the form",async()=>{
 for(const [name,size,digest] of [["too-much",100000,undefined],["too-little",300000,undefined]] as const){
  if(!mac)break;
  const path=join(root,name),content=bytesOf("repeat",200000);
  await expect(put(targets,path,content,30000,size)).rejects.toThrow();expect([name,digest,existsSync(path)]).toEqual([name,undefined,false]);
 }
 const target:CasTargetV1=await targets.open(join(root,"given-up"),200000);await target.write(bytesOf("repeat",100000));await target.discard();
 expect(existsSync(join(root,"given-up"))).toBe(false);
});

test.if(mac)("a file that does not read back is removed, and from then on every file is plain",async()=>{
 const lines:string[]=[],own=mkdtempSync(join(base,"cas-compressed-mismatch-")),all=await createCompressedCasTargetsV1({root:own,say:line=>lines.push(line),workers:0});
 const path=join(own,"wrong"),target=await all.open(path,200000);await target.write(bytesOf("repeat",200000));
 await expect(target.close(()=>"0".repeat(64))).rejects.toThrow("does not read back");await target.discard();
 expect([existsSync(path),lines.length]).toEqual([false,1]);
 expect(await put(all,join(own,"next"),bytesOf("repeat",200000),50000)).toBe("plain");await all.close();rmSync(own,{recursive:true,force:true});
});

test("a volume that cannot hold the mark keeps every file plain and says so once, in both languages",async()=>{
 const lines:string[]=[],own=mkdtempSync(join(base,"cas-compressed-refused-"));
 for(const mark of [async()=>undefined,async()=>({mark:()=>false})]){
  lines.length=0;const all=await createCompressedCasTargetsV1({root:own,say:line=>lines.push(line),workers:0,mark});
  expect(await put(all,join(own,"file"+lines.length+Math.random()),bytesOf("repeat",200000),50000)).toBe("plain");
  expect(lines.length).toBe(1);expect(lines[0]).toContain("keeps its files plain");expect(lines[0]).toContain("unverdichtet");await all.close();
 }
 expect(readdirSync(join(own,"v1","t"))).toEqual([]);rmSync(own,{recursive:true,force:true});
});

test.if(mac)("threads and the calling thread give the same pieces, and lost threads lose no file",async()=>{
 const encode=(await casPieceEncoderV1())!,pool=createCasPiecePoolV1(encode,2),content=bytesOf("mixed",1048576);
 for(let wait=0;wait<200&&pool.stats().workers<2;wait++)await Bun.sleep(25);expect(pool.stats().workers).toBe(2);
 const waiting=Array.from({length:12},()=>pool.compress(content.slice()));await pool.close();
 for(const pieces of await Promise.all(waiting))expect(sha(Buffer.concat(pieces))).toBe(sha(Buffer.concat(encode(content))));
 expect(pool.stats().threaded).toBe(12);expect(sha(Buffer.concat(await pool.compress(content)))).toBe(sha(Buffer.concat(encode(content))));
},30000);

test.if(mac)("eight files at once keep their own content",async()=>{
 const contents=Array.from({length:8},(_,index)=>Buffer.concat([bytesOf("repeat",400000+index*7777),Buffer.from("file "+index)]));
 expect(await Promise.all(contents.map((content,index)=>put(targets,join(root,"at-once"+index),content,10007*(index+1))))).toEqual(contents.map(()=>"compressed"));
 for(const [index,content] of contents.entries())expect(sha(readFileSync(join(root,"at-once"+index)))).toBe(sha(content));
});
