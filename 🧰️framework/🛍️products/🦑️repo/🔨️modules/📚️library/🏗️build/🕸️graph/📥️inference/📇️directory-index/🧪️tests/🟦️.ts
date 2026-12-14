/** 📇️ Contract: one walk builds the directory index of a slice and every consumer reads it; a change feed reads only the directories of the changed paths; a gap reads the whole tree once; the listing equals an independent Python walk; a cancelled build stops. Reads are counted through the injected directory port.
 * @see ../🟨️.mjs */
import{afterAll,expect,test}from"bun:test";
import{mkdirSync,mkdtempSync,readdirSync,realpathSync,rmSync,symlinkSync,writeFileSync}from"node:fs";
import{readdir}from"node:fs/promises";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{spawnSync}from"node:child_process";
import{buildDirectoryIndexV1,directoryPathsV1,entriesOfV1,refreshDirectoryIndexV1,walkDirectoryIndexV1}from"../🟨️.mjs";
import schema from"../🧬️schema/🔣️.json"with{type:"json"};

const roots:string[]=[],oracle=join(import.meta.dir,"🐍️oracle.py");
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const skipped=new Set(["🗿️artifacts","node_modules"]),descend=(_path:string,name:string)=>!skipped.has(name);
const tree=()=>{
 const root=mkdtempSync(join(realpathSync(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir()),"directory-index-"));roots.push(root);
 for(let a=0;a<5;a++)for(let b=0;b<4;b++)for(let c=0;c<3;c++){const directory=join(root,`📦️group${a}`,`🦀️crate${b}`,`🧪️part${c}`);mkdirSync(directory,{recursive:true});writeFileSync(join(directory,"src.txt"),"x");if(c===0)writeFileSync(join(root,`📦️group${a}`,`🦀️crate${b}`,"Cargo.toml"),"[package]");}
 mkdirSync(join(root,"🗿️artifacts","hidden"),{recursive:true});writeFileSync(join(root,"🗿️artifacts","hidden","Cargo.toml"),"");
 symlinkSync(join(root,"📦️group0"),join(root,"🔗️link"));
 return root;
};
const counted=()=>{const reads:string[]=[];return{reads,readDirectory:async(path:string)=>{reads.push(path);return readdir(path,{withFileTypes:true});}};};
const listing=(index:Awaited<ReturnType<typeof buildDirectoryIndexV1>>)=>{const directories:string[]=[],manifests:string[]=[];directories.push("");walkDirectoryIndexV1(index,(path,kind,name)=>{if(kind==="d")directories.push(path);if(kind==="f"&&name==="Cargo.toml")manifests.push(path);});return{directories:directories.sort(),manifests:manifests.sort()};};

test("the index lists the same directories and manifests as the independent Python walk",async()=>{
 const root=tree(),index=await buildDirectoryIndexV1({root,descend}),run=spawnSync("python3",["-I",oracle,root,...skipped],{encoding:"utf8",maxBuffer:1<<26});
 expect(run.status,run.stderr).toBe(0);
 const expected=JSON.parse(run.stdout) as{directories:string[];manifests:string[]},actual=listing(index);
 expect(actual.manifests).toEqual(expected.manifests);
 expect(actual.directories.filter(path=>path!=="🗿️artifacts"&&path!=="🔗️link")).toEqual(expected.directories.filter(path=>!path.startsWith("🔗️link")));
 expect(entriesOfV1(index,"📦️group0")!.length).toBe(4);
},60000);

test("five consumers over one index make one walk, not five",async()=>{
 const root=tree(),port=counted(),index=await buildDirectoryIndexV1({root,descend,readDirectory:port.readDirectory});
 const directories=listing(index).directories.length-1;
 const results=[1,2,3,4,5].map(()=>listing(index));
 expect(port.reads.length).toBe(index.reads);expect(index.reads).toBeLessThanOrEqual(directories+2);
 for(const result of results)expect(result).toEqual(results[0]);
 const separate=counted();for(let consumer=0;consumer<5;consumer++)await buildDirectoryIndexV1({root,descend,readDirectory:separate.readDirectory});
 expect(separate.reads.length).toBe(5*index.reads);
},60000);

test("one changed file is zero walks and one directory read, and equals a fresh build",async()=>{
 const root=tree(),index=await buildDirectoryIndexV1({root,descend}),port=counted();
 writeFileSync(join(root,"📦️group3","🦀️crate2","🧪️part1","Cargo.toml"),"[package]");
 const next=await refreshDirectoryIndexV1(index,{paths:["📦️group3/🦀️crate2/🧪️part1/Cargo.toml"]},{readDirectory:port.readDirectory});
 expect(port.reads.length).toBe(1);expect(next.reads).toBe(1);
 expect(listing(next)).toEqual(listing(await buildDirectoryIndexV1({root,descend})));
 expect(listing(index).manifests).not.toContain("📦️group3/🦀️crate2/🧪️part1/Cargo.toml");
},60000);

test("a new directory is read below itself, a removed directory leaves the index, both equal a fresh build",async()=>{
 const root=tree(),index=await buildDirectoryIndexV1({root,descend}),port=counted();
 mkdirSync(join(root,"📦️group1","🆕️fresh","deep"),{recursive:true});writeFileSync(join(root,"📦️group1","🆕️fresh","deep","Cargo.toml"),"");
 rmSync(join(root,"📦️group2","🦀️crate0"),{recursive:true,force:true});
 const next=await refreshDirectoryIndexV1(index,{paths:["📦️group1/🆕️fresh","📦️group2/🦀️crate0"]},{readDirectory:port.readDirectory});
 expect(port.reads.length).toBeLessThanOrEqual(5);
 expect(listing(next)).toEqual(listing(await buildDirectoryIndexV1({root,descend})));
},60000);

test("a gap in the feed is one full walk",async()=>{
 const root=tree(),index=await buildDirectoryIndexV1({root,descend}),port=counted();
 const next=await refreshDirectoryIndexV1(index,{paths:[],gap:true},{readDirectory:port.readDirectory});
 expect(port.reads.length).toBe(index.reads);expect(listing(next)).toEqual(listing(index));
},60000);

test("a cancelled build stops before the whole tree is read, and a finished build reports its progress",async()=>{
 const root=tree(),control=new AbortController(),port=counted();
 await expect(buildDirectoryIndexV1({root,descend,signal:control.signal,readDirectory:async path=>{if(port.reads.length===20)control.abort();return port.readDirectory(path);}})).rejects.toThrow();
 const whole=await buildDirectoryIndexV1({root,descend}),rows:{done:number;total:number}[]=[];
 await buildDirectoryIndexV1({root,descend,progress:row=>{rows.push(row);}});
 expect(port.reads.length).toBeLessThan(whole.reads);expect(rows.at(-1)).toEqual({phase:"directory-index",done:whole.reads,total:whole.reads});
},60000);

/** 🪶️ The index of a big tree stays small: the retained memory per directory is bounded by the schema, measured on about 65,000 generated directories with realistic names (no disk), after a forced collection. */
test("the retained memory of the index is below the bound per directory",async()=>{
 let counter=0;const fan=2,depth=16,entry=(name:string,directory:boolean)=>({name,isDirectory:()=>directory,isFile:()=>!directory,isSymbolicLink:()=>false});
 let total=0;const readDirectory=async(path:string)=>{const level=path.split("/").length-1;const rows=[entry("📋️project.json",false),entry("Cargo.toml",false),entry("src.rs",false)];if(level<depth)for(let child=0;child<fan;child++)rows.push(entry(`🦀️component-${counter++}-with-a-descriptive-name`,true));return rows;};
 Bun.gc(true);const before=process.memoryUsage();
 const index=await buildDirectoryIndexV1({root:"/generated",readDirectory:readDirectory as never});
 Bun.gc(true);await Bun.sleep(50);Bun.gc(true);const after=process.memoryUsage();total=index.directoryCount;
 const retained=(after.heapUsed+after.external+after.arrayBuffers)-(before.heapUsed+before.external+before.arrayBuffers);
 expect(total).toBeGreaterThan(30000);expect(retained/total).toBeLessThan(schema.definitions.Policy.const.maximumBytesPerDirectory);
 expect(entriesOfV1(index,"")!.length).toBe(3+fan);
},120000);
