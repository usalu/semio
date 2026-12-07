import {afterAll,expect,test} from "bun:test";
import fg from "fast-glob";
import {mkdirSync,mkdtempSync,readFileSync,readdirSync,rmSync,statSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {SCHEMA_INDEX_DIRECTORY,mutationSchemaDocumentIndexShardsProjection,schemaIndexShardPathV1} from "../../🗂️schema-index/🟦️.ts";
import {writeProjectionIfChangedV1} from "../🔬️rust-package-commands/🟦️.ts";

/** 🧊️ The schema document index is a pure function of the tracked schema tree: the same tree gives the same bytes at any path, in any creation order, on any machine; machine-local directories named in the ignore list never enter it; an unchanged projection is not rewritten. */
const scratch=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR||tmpdir(),"r205-index-"));
afterAll(()=>{rmSync(scratch,{recursive:true,force:true});});

const bytesOf=(root:string):string=>mutationSchemaDocumentIndexShardsProjection(root).map(shard=>`${shard.path}\n${shard.text}`).join("");
const rootsOf=(root:string):Record<string,Record<string,string>>=>Object.fromEntries(mutationSchemaDocumentIndexShardsProjection(root).map(shard=>[shard.root,(JSON.parse(shard.text) as {documents:Record<string,string>}).documents]));

const FILES:readonly (readonly [string,string])[]=[
 ["🧰️framework/🔨️modules/alpha/🧬️schema/🔣️.json","https://x.example/alpha"],
 ["🧰️framework/🔨️modules/alpha/🧬️schema/sub/🔣️.json","https://x.example/alpha/sub"],
 ["🧰️framework/🔨️modules/beta/🧬️schema/🔣️.json","https://x.example/beta"],
 ["✏️s/🔌️plugins/p1/🧬️schema/🔣️.json","https://x.example/p1"],
 ["✏️s/🔌️plugins/p1/🧬️schema/🧬️mutations/m/🧬️schema/🔣️.json","https://x.example/p1/m"],
 ["✏️s/🔌️plugins/p1/🧪️tests/🧬️schema/🔣️.json","https://x.example/specimen"],
 ["✏️s/🔌️plugins/p2/🧬️schema/🔣️.json","https://x.example/p2"],
];
const GHOST:readonly (readonly [string,string])[]=[["temp/🔨️modules/ghost/🧬️schema/🔣️.json","https://x.example/ghost"],["local/🔌️plugins/ghost2/🧬️schema/🔣️.json","https://x.example/ghost2"]];

function tree(name:string,files:readonly (readonly [string,string])[],ignore?:string):string{
 const root=join(scratch,name);mkdirSync(root,{recursive:true});
 if(ignore!==undefined)writeFileSync(join(root,".gitignore"),ignore);
 for(const [path,id] of files){const target=join(root,path);mkdirSync(dirname(target),{recursive:true});writeFileSync(target,JSON.stringify({$id:id,type:"object"}));}
 return root;
}

test("the same tree gives byte-identical output at another absolute path and in the reverse creation order, with LF only and no path of the machine",()=>{
 const first=tree("a/ws",FILES),second=tree("b/deeper/still/ws",[...FILES].reverse());
 const left=bytesOf(first),right=bytesOf(second);
 expect(right).toBe(left);expect(bytesOf(first)).toBe(left);
 expect(left.includes("\r")).toBe(false);expect(left.endsWith("}\n")&&!left.endsWith("\n\n")).toBe(true);
 expect(left.includes(scratch)).toBe(false);expect(left.includes("/private/")||left.includes("/Users/")).toBe(false);
 const roots=Object.keys(rootsOf(first));expect(roots).toEqual([...roots].sort());
});

test("the documents are the ones an independent glob finds, without the specimen collection",async()=>{
 const root=tree("c/ws",FILES),projected=rootsOf(root);
 expect(Object.keys(projected)).toEqual(["✏️s/🔌️plugins/p1","✏️s/🔌️plugins/p1/🧬️schema","✏️s/🔌️plugins/p2","🧰️framework/🔨️modules/alpha","🧰️framework/🔨️modules/beta"].filter(key=>key in projected));
 for(const [rootPath,documents] of Object.entries(projected)){
  const files=await fg("**/🧬️schema/**/*.json",{cwd:join(root,rootPath),onlyFiles:true,dot:false,followSymbolicLinks:false,ignore:["**/target/**","**/node_modules/**","**/dist/**","**/🗑️generated/**","**/📦️packages/**","**/🧪️tests/**"]});
  const ids=files.map(file=>JSON.parse(readFileSync(join(root,rootPath,file),"utf8")).$id as string).sort();
  const found=Object.keys(documents).sort();
  if(!rootPath.endsWith("🧬️schema"))expect(found,rootPath).toEqual(ids);
 }
 expect(JSON.stringify(projected).includes("specimen")).toBe(false);
});

test("a directory the ignore list names is machine-local: it never changes the bytes; without the entry the same directory would",()=>{
 const clean=bytesOf(tree("d/ws",FILES,"temp\nlocal\n# comment\n*.log\n/old\n"));
 const withGhost=bytesOf(tree("e/ws",[...FILES,...GHOST],"temp\nlocal\n# comment\n*.log\n/old\n"));
 expect(withGhost).toBe(clean);expect(clean.includes("ghost")).toBe(false);
 const unprotected=bytesOf(tree("f/ws",[...FILES,...GHOST]));
 expect(unprotected).not.toBe(clean);expect(unprotected.includes("ghost")).toBe(true);
});

test("anchored ignored directories exclude only their workspace paths in discovery and document traversal",async()=>{
 const fixture=JSON.parse(readFileSync(new URL("../🧫️fixtures/🗂️schema-anchored-ignore/🔣️.json",import.meta.url),"utf8")) as {ignore:string;source:[string,string][];ignored:[string,string][];expectedIds:string[]};
 const clean=tree("anchored-clean/ws",fixture.source,fixture.ignore),dirty=tree("anchored-dirty/ws",[...fixture.source,...fixture.ignored],fixture.ignore);
 const projection=bytesOf(dirty),roots=rootsOf(dirty);
 expect(projection).toBe(bytesOf(clean));
 const files=await fg("**/🧬️schema/**/*.json",{cwd:dirty,onlyFiles:true,dot:false,followSymbolicLinks:false,ignore:["units/**","🧰️framework/🔨️modules/alpha/hidden/**","🧰️framework/🔨️modules/blocked/**"]});
 const oracle=files.map(file=>JSON.parse(readFileSync(join(dirty,file),"utf8")).$id as string).sort();
 expect(oracle).toEqual(fixture.expectedIds);
 expect(Object.values(roots).flatMap(documents=>Object.keys(documents)).sort()).toEqual(oracle);
});

test("an unchanged projection is not rewritten: same inode, same modification time; a changed one is",async()=>{
 const path=join(scratch,"index.json"),text=bytesOf(tree("g/ws",FILES));
 expect(writeProjectionIfChangedV1(path,text)).toBe("written");
 const before=statSync(path,{bigint:true});await new Promise(done=>setTimeout(done,20));
 expect(writeProjectionIfChangedV1(path,text)).toBe("unchanged");
 const after=statSync(path,{bigint:true});expect(after.ino).toBe(before.ino);expect(after.mtimeNs).toBe(before.mtimeNs);
 expect(writeProjectionIfChangedV1(path,text+" ")).toBe("written");expect(readFileSync(path,"utf8")).toBe(text+" ");
});

test("the committed shards are content-stable: one shard per root at its mirrored path, LF, one final newline, sorted keys, no absolute path",()=>{
 const directory=new URL(`../../${SCHEMA_INDEX_DIRECTORY.split("/").at(-1)}/`,import.meta.url);
 const files:string[]=[];
 const walk=(path:URL,relative:string):void=>{for(const entry of readdirSync(path,{withFileTypes:true})){const next=`${relative}${entry.name.normalize("NFC")}`;if(entry.isDirectory())walk(new URL(`${encodeURIComponent(entry.name)}/`,path),`${next}/`);else files.push(next);}};
 walk(directory,"");
 expect(files.length).toBeGreaterThan(0);
 for(const file of files){
  const text=readFileSync(new URL(file.split("/").map(encodeURIComponent).join("/"),directory),"utf8");
  expect(text.includes("\r")).toBe(false);expect(text.endsWith("}\n")&&!text.endsWith("\n\n")).toBe(true);
  const shard=JSON.parse(text) as {schema:string;root:string;documents:Record<string,string>};
  expect(shard.schema).toBe("semio.dsl.mutation-schema-document-index-shard/v1");
  expect(schemaIndexShardPathV1(shard.root).normalize("NFC")).toBe(`${SCHEMA_INDEX_DIRECTORY}/${file}`.normalize("NFC"));
  expect(`${SCHEMA_INDEX_DIRECTORY}/${file}`.length,file).toBeLessThanOrEqual(256);
  const ids=Object.keys(shard.documents);expect(ids,file).toEqual([...ids].sort((left,right)=>left<right?-1:left>right?1:0));
  for(const path of Object.values(shard.documents)){expect(path.startsWith(`${shard.root}/`)&&!(/^[A-Za-z]:/u.test(path)||path.includes("\\")||path.includes(".."))).toBe(true);}
  expect(JSON.stringify(shard,null,2)+"\n").toBe(text);
 }
});
