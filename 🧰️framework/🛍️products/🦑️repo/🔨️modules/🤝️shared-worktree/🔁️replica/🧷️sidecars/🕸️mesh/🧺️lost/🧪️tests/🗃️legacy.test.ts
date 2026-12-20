/** 🗂️ Contract: the ops `entries`, `tree` and `fetch` of the gate verb `lost` list and read the older children of `.cache/f/lost` that are no rounds (`<hlc>` folders without a manifest, `index-` copies, jsonl files) with paging, a lower time bound and the same protections as the rounds (no link followed, no `..` or separator, no round name, size bounds); the vectors of the JSON fixture are language-agnostic and the Python oracle replays them with `os` and `hashlib` only.
 * @see ../🟨️.mjs
 * @see ./🧫️fixtures/🗃️legacy.json */
import{afterEach,expect,test}from"bun:test";
import{mkdirSync,mkdtempSync,readdirSync,rmSync,symlinkSync,utimesSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{dirname,join}from"node:path";
import{Readable}from"node:stream";
import{lostEntriesV1,lostFilesReadV1,lostTreeV1}from"../🟨️.mjs";
import{meshGateVersionV1,meshLostV1,meshNoticeV1,meshPolicyV1}from"../../🟨️.mjs";
import vectors from"./🧫️fixtures/🗃️legacy.json"with{type:"json"};

const policy=vectors.policy,scratch:string[]=[];
afterEach(()=>{for(const path of scratch.splice(0))rmSync(path,{recursive:true,force:true});});
const lostOf=(root:string):string=>join(root,".cache","f","lost");
const stamp=(path:string,ms:number):void=>{const time=new Date(ms);utimesSync(path,time,time);};
function build():string{
 const root=mkdtempSync(join(tmpdir(),"semio-legacy-"));scratch.push(root);
 const base=lostOf(root);mkdirSync(base,{recursive:true});
 writeFileSync(join(root,"outside.txt"),"OUTSIDE");
 for(const row of vectors.elsewhere){const file=join(root,"elsewhere",row.path);mkdirSync(dirname(file),{recursive:true});writeFileSync(file,row.content);}
 for(const node of vectors.nodes){
  const path=join(base,...node.path.split("/"));
  if(node.type==="file"){mkdirSync(dirname(path),{recursive:true});writeFileSync(path,node.content!);stamp(path,node.mtime!);}
  if(node.type==="link"){mkdirSync(dirname(path),{recursive:true});symlinkSync(node.target!.replace("{root}",root),path);}
 }
 for(const node of vectors.nodes)if(node.type==="dirtime")stamp(join(base,...node.path.split("/")),node.mtime!);
 return root;
}
const plain=(rows:readonly {kind?:string;writtenMs?:number|null;mtimeMs?:number|null}[])=>rows.map(row=>row.kind==="l"?{...row,...("writtenMs" in row?{writtenMs:null}:{mtimeMs:null})}:row);

test("the shipped policy carries the bounds of the older entries and the gate version is raised with it",()=>{
 const legacy=meshPolicyV1.lost.legacy;
 for(const key of ["maximumNameCharacters","defaultPage","maximumPage","maximumTreeFiles","maximumTreeDepth"])expect(legacy[key as keyof typeof legacy],key).toBeGreaterThan(0);
 expect(meshPolicyV1.gateVersion).toBe(meshGateVersionV1);
 for(const key of ["lost.entries-listed","lost.tree-listed","lost.files-read"]){const notice=meshNoticeV1(key,{entries:1,directory:"d",files:1,entry:"e",truncated:0,bytes:2,refused:0,rest:0});expect(notice.en,key).not.toContain("{");expect(notice.de,key).not.toContain("{");}
});

test("the listing of the older entries answers every vector and leaves out rounds, names with control characters and the manifest name",()=>{
 const root=build();
 for(const row of vectors.entries){const answer=lostEntriesV1(root,row.request,policy as never);expect({rows:plain(answer.rows),next:answer.next},row.id).toEqual({rows:plain(row.expected.rows as never),next:row.expected.next});}
 const names=lostEntriesV1(root,{limit:4},policy as never).rows.map(row=>row.entry);
 expect(names).not.toContain("1700000100000-000000000001");expect(names).not.toContain("bad\nname");
});

test("the tree of one entry answers every vector and never enters a link",()=>{
 const root=build();
 for(const row of vectors.trees){const answer=lostTreeV1(root,row.entry,policy as never);expect({rows:plain(answer.rows),truncated:answer.truncated,...answer.error===undefined?{}:{error:answer.error}},row.id).toEqual({rows:plain(row.expected.rows as never),truncated:row.expected.truncated,...(row.expected as {error?:string}).error===undefined?{}:{error:(row.expected as {error?:string}).error}});}
});

test("reading named files answers every vector, within the size bounds, and refuses links, odd paths and round names",()=>{
 const root=build();
 for(const row of vectors.fetches)expect(lostFilesReadV1(root,row.files,policy as never),row.id).toEqual({version:1,...row.expected});
});

test("the gate verb answers entries, tree and fetch bilingual and writes nothing",async()=>{
 const root=build(),entry=mkdtempSync(join(tmpdir(),"semio-legacy-entry-")),before=readdirSync(lostOf(root)).sort(),saved=process.env.SEMIO_FLEET_ENTRY_DIR;scratch.push(entry);
 writeFileSync(join(entry,"entry.json"),JSON.stringify({worktree:root}));process.env.SEMIO_FLEET_ENTRY_DIR=entry;
 try{
  const ask=(request:unknown)=>meshLostV1(Readable.from([Buffer.from(JSON.stringify(request))]) as never,"linux");
  const listed=await ask({op:"entries",limit:2}) as {rows:{entry:string}[];notice:{en:string;de:string}};
  expect(listed.rows.map(row=>row.entry)).toEqual(["1700000000000-info-exclude","1797559724261-000000-g1-m14"]);expect(listed.notice.en).toContain("2 older entries");expect(listed.notice.de).toContain("2 ältere");
  const tree=await ask({op:"tree",entry:"1797559724261-000000-g1-m14"}) as {rows:unknown[];notice:{en:string}};expect(tree.rows.length).toBe(5);expect(tree.notice.en).toContain("files below the entry");
  const read=await ask({op:"fetch",files:[{entry:"index-1797559724261",path:""}]}) as {rows:{base64:string}[]};expect(Buffer.from(read.rows[0].base64,"base64").toString("utf8")).toBe("INDEXDATA");
  expect(readdirSync(lostOf(root)).sort()).toEqual(before);
 }finally{if(saved===undefined)delete process.env.SEMIO_FLEET_ENTRY_DIR;else process.env.SEMIO_FLEET_ENTRY_DIR=saved;}
});
