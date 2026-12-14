/** 🤝️ Contract: n consumers that ask at once make one walk, a change feed costs the directories of the changed paths, a gap one full walk, an impatient consumer does not cancel the others, and a closed index refuses.
 * @see ../🟨️.mjs */
import{afterAll,expect,test}from"bun:test";
import{mkdirSync,mkdtempSync,realpathSync,rmSync,writeFileSync}from"node:fs";
import{readdir}from"node:fs/promises";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{sharedDirectoryIndexV1}from"../🟨️.mjs";
import{walkDirectoryIndexV1}from"../../🟨️.mjs";

const roots:string[]=[];afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const tree=()=>{const root=mkdtempSync(join(realpathSync(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir()),"shared-index-"));roots.push(root);for(let a=0;a<4;a++)for(let b=0;b<3;b++){mkdirSync(join(root,`📦️g${a}`,`🦀️c${b}`),{recursive:true});writeFileSync(join(root,`📦️g${a}`,`🦀️c${b}`,"Cargo.toml"),"");}return root;};
const counted=()=>{const reads:string[]=[];return{reads,readDirectory:async(path:string)=>{reads.push(path);await Bun.sleep(1);return readdir(path,{withFileTypes:true}) as never;}};};
const manifests=(index:Parameters<typeof walkDirectoryIndexV1>[0])=>{const found:string[]=[];walkDirectoryIndexV1(index,(path,kind,name)=>{if(kind==="f"&&name==="Cargo.toml")found.push(path);});return found.sort();};

test("five consumers that ask at once make one walk",async()=>{
 const root=tree(),port=counted(),shared=sharedDirectoryIndexV1({root,readDirectory:port.readDirectory});
 const answers=await Promise.all([1,2,3,4,5].map(()=>shared.get()));
 expect(new Set(answers).size).toBe(1);expect(port.reads.length).toBe(answers[0]!.reads);expect(manifests(answers[0]!).length).toBe(12);
 shared.close();
},60000);

test("a change feed makes the next ask one directory read and a gap one full walk",async()=>{
 const root=tree(),port=counted(),shared=sharedDirectoryIndexV1({root,readDirectory:port.readDirectory}),first=await shared.get();
 writeFileSync(join(root,"📦️g1","🦀️c1","Cargo.toml.new"),"");port.reads.length=0;
 shared.note({paths:["📦️g1/🦀️c1/Cargo.toml.new"]});const second=await shared.get();
 expect(port.reads.length).toBe(1);expect(second).not.toBe(first);
 port.reads.length=0;shared.note({paths:[],gap:true});const third=await shared.get();expect(port.reads.length).toBe(third.reads);
 shared.close();
},60000);

test("a consumer that gives up does not cancel the build of the others, and a closed index refuses",async()=>{
 const root=tree(),port=counted(),shared=sharedDirectoryIndexV1({root,readDirectory:port.readDirectory}),control=new AbortController(),impatient=shared.get({signal:control.signal}),patient=shared.get();
 control.abort();await expect(impatient).rejects.toThrow();
 expect(manifests(await patient).length).toBe(12);
 shared.close();await expect(shared.get()).rejects.toThrow("closed");
},60000);
