/** 🧩️ Contract: the gate verb `read` serves a file above its one-file limit in `{path,offset,length}` parts with the size and sha256 of the whole file under the same path protection, a whole-file request answers as before, and the shipped gate version is the one its schema names; the vectors are the `parts` of the JSON fixture, played by the Python oracle too.
 * With `digests` the same verb answers the sha256 of each file without content, equal to Python `hashlib` (vectors `digests`).
 * @see ../🟨️.mjs
 * @see ./🧫️fixtures/🔣️.json */
import{afterEach,expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{createHash}from"node:crypto";
import{appendFileSync,mkdirSync,mkdtempSync,readFileSync,readSync,rmSync,symlinkSync,utimesSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{dirname,join}from"node:path";
import{lostReadV1}from"../🟨️.mjs";
import{meshGateVersionOfV1,meshGateVersionV1,meshInstallLocalGateV1,meshNoticeV1,meshPolicyV1,meshSchemaV1}from"../../🟨️.mjs";
import{validateJsonSchemaSubset}from"../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import vectors from"./🧫️fixtures/🔣️.json"with{type:"json"};

const scratch:string[]=[],policy=vectors.policy,texts=new Map(vectors.parts.tree.map(file=>[file.path,file.text]));
afterEach(()=>{for(const path of scratch.splice(0))rmSync(path,{recursive:true,force:true});});
const directory=(name:string):string=>{const root=mkdtempSync(join(tmpdir(),name));scratch.push(root);return root;};
const write=(root:string,path:string,text:string|Buffer):string=>{const file=join(root,...path.split("/"));mkdirSync(dirname(file),{recursive:true});writeFileSync(file,text);return file;};
const build=()=>{const root=directory("semio-parts-");for(const file of vectors.parts.tree)write(root,file.path,file.text);return root;};
const digest=(data:string|Buffer)=>createHash("sha256").update(data).digest("hex");
type Row={path:string;offset?:number;length?:number;end?:boolean;error?:string};
const expectedRow=(row:Row)=>{
 if(row.error!==undefined)return row;
 const data=Buffer.from(texts.get(row.path)!),start=row.offset??0;
 return{...row,bytes:data.length,mtimeMs:expect.any(Number),sha256:digest(data),base64:data.subarray(start,start+(row.length??data.length)).toString("base64")};
};

test("every part vector answers as the fixture says and every request entry of a served part fits the schema",()=>{
 const root=build();
 for(const row of vectors.parts.cases){
  const result=lostReadV1(root,row.paths as never,policy as never);
  expect<unknown>(result.rows,row.name).toEqual(row.expected.rows.map(expectedRow));expect<unknown>(result.rest,row.name).toEqual(row.expected.rest);
  if(result.rows.every(item=>!("error"in item)))for(const entry of row.paths)expect(validateJsonSchemaSubset(meshSchemaV1.definitions.ReadEntry as never,entry,meshSchemaV1 as never),row.name).toEqual([]);
 }
});

test("a file above the shipped limit is fetched part by part until end and put together equals the original",()=>{
 const root=directory("semio-parts-big-"),original=Buffer.alloc(3_900_000);
 for(let at=0;at<original.length;at++)original[at]=(at*31+(at>>>11))&255;
 write(root,"deep/big.bin",original);
 const shipped=meshPolicyV1.lost,pieces:Buffer[]=[];let offset=0,sha="",mtime=0,calls=0;
 for(;;){
  const [row]=lostReadV1(root,[{path:"deep/big.bin",offset,length:shipped.maximumReadFileBytes}],shipped as never).rows as readonly any[];
  calls++;expect(row.error).toBeUndefined();
  if(calls===1){sha=row.sha256;mtime=row.mtimeMs;}
  expect([row.sha256,row.mtimeMs,row.bytes]).toEqual([sha,mtime,original.length]);
  pieces.push(Buffer.from(row.base64,"base64"));offset+=row.length;
  if(row.end)break;
 }
 expect(calls).toBe(4);expect(Buffer.concat(pieces).equals(original)).toBe(true);expect(digest(Buffer.concat(pieces))).toBe(sha);
});

test("a change between two parts shows in the digest and the time of the whole file",()=>{
 const root=build(),ask=(offset:number)=>lostReadV1(root,[{path:"big/file.txt",offset,length:6}],policy as never).rows[0] as any;
 const first=ask(0),file=write(root,"big/file.txt","0123456789abcdeF");utimesSync(file,new Date(first.mtimeMs+5000),new Date(first.mtimeMs+5000));
 const second=ask(6);
 expect(second.sha256).not.toBe(first.sha256);expect(second.mtimeMs).not.toBe(first.mtimeMs);
});

test("a file written while a part is read is changed, and a cancelled read is cancelled",()=>{
 const root=build(),file=join(root,"big","file.txt"),ask=[{path:"big/file.txt",offset:0,length:6}];
 let chunks=0;
 const readAt=(fd:number,buffer:Buffer,position:number)=>{const count=readSync(fd,buffer,0,buffer.length,position);if(++chunks===1)appendFileSync(file,"!");return count;};
 expect(lostReadV1(root,ask,policy as never,{readAt}).rows).toEqual([{path:"big/file.txt",error:"changed"}]);
 expect(lostReadV1(root,ask,policy as never,{cancelled:()=>true}).rows).toEqual([{path:"big/file.txt",error:"cancelled"}]);
});

test("a part follows no symbolic link, on the way or as the file, and writes nothing",()=>{
 const root=build(),outside=directory("semio-parts-outside-");write(outside,"s.txt","secret");
 symlinkSync(join(root,"big"),join(root,"alias"));symlinkSync(outside,join(root,"out"));symlinkSync(join(outside,"s.txt"),join(root,"big","leak"));symlinkSync("file.txt",join(root,"big","same"));
 const rows=lostReadV1(root,["alias/file.txt","out/s.txt","big/leak","big/same"].map(path=>({path,offset:0,length:6})),{...policy,maximumReadPaths:10} as never).rows;
 expect(rows.map(row=>"error"in row?row.error:"ok")).toEqual(["link","link","link","link"]);
});

test("the schema names the version of the shipped gate, and an older provisioner leaves a higher gate in place",()=>{
 expect(meshPolicyV1.gateVersion).toBe(meshGateVersionV1);
 const mesh=directory("semio-gate-keep-"),newer=`export const meshGateVersionV1=${meshGateVersionV1+1};\n`;write(mesh,"mesh.mjs",newer);
 expect(meshInstallLocalGateV1(mesh)).toBe(false);expect(readFileSync(join(mesh,"mesh.mjs"),"utf8")).toBe(newer);
 expect(meshGateVersionOfV1(newer)).toBe(meshGateVersionV1+1);
});

test("every digest vector answers without content, under the protections of a read",()=>{
 const root=build();
 for(const row of vectors.digests){
  const result=lostReadV1(root,row.paths as never,policy as never,{},true);
  expect(result.digests).toBe(true);
  expect<unknown>(result.rows,row.name).toEqual(row.expected.rows.map((item:{path:string;error?:string})=>item.error!==undefined?item:{path:item.path,bytes:Buffer.byteLength(texts.get(item.path)!),mtimeMs:expect.any(Number),sha256:digest(texts.get(item.path)!)}));
  expect<unknown>(result.rest,row.name).toEqual(row.expected.rest);
 }
 expect(lostReadV1(root,["big/exact.txt"],policy as never).rows[0]).toHaveProperty("base64");
});

test("the digests of binary files above the content limit equal those of Python hashlib",()=>{
 const root=directory("semio-digests-"),shipped=meshPolicyV1.lost,paths=[0,1,65_536,3_900_000].map((size,index)=>{const data=Buffer.alloc(size);for(let at=0;at<size;at++)data[at]=(at*7+index+(at>>>9))&255;write(root,`deep/${index}.bin`,data);return`deep/${index}.bin`;});
 const python=spawnSync("python3",["-I","-c","import hashlib,json,os,sys\nprint(json.dumps([hashlib.sha256(open(os.path.join(sys.argv[1],p),'rb').read()).hexdigest() for p in sys.argv[2:]]))",root,...paths],{encoding:"utf8"});
 expect(python.status,python.stderr).toBe(0);
 const result=lostReadV1(root,paths,shipped as never,{},true);
 expect(result.rows.map((row:any)=>row.sha256)).toEqual(JSON.parse(python.stdout));expect(result.rest).toEqual([]);
 expect(result.rows.some(row=>"base64"in row)).toBe(false);
});

test("a digest follows no symbolic link, a file written while it is hashed is changed, and the shipped bounds and texts are declared",()=>{
 const root=build(),outside=directory("semio-digests-outside-");write(outside,"s.txt","secret");
 symlinkSync(join(root,"big"),join(root,"alias"));symlinkSync(outside,join(root,"out"));symlinkSync(join(outside,"s.txt"),join(root,"big","leak"));
 expect(lostReadV1(root,["alias/file.txt","out/s.txt","big/leak"],policy as never,{},true).rows.map((row:any)=>row.error)).toEqual(["link","link","link"]);
 let chunks=0;
 const file=join(root,"big","file.txt"),readAt=(fd:number,buffer:Buffer,position:number)=>{const count=readSync(fd,buffer,0,buffer.length,position);if(++chunks===1)appendFileSync(file,"!");return count;};
 expect(lostReadV1(root,["big/file.txt"],policy as never,{readAt},true).rows).toEqual([{path:"big/file.txt",error:"changed"}]);
 expect([meshPolicyV1.lost.maximumDigestPaths,meshPolicyV1.lost.maximumDigestTotalBytes]).toEqual([2000,268435456]);
 const notice=meshNoticeV1("lost.hashed",{files:1,bytes:2,refused:0,rest:0});expect(notice.en).not.toContain("{");expect(notice.de).not.toContain("{");
});
