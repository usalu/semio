/** 📇️ Contract: the manifest scope read from the shared directory index is the manifest scope of the walk, path for path and in the same order, and reading it makes no directory read.
 * @see ../../🟨️.mjs */
import{afterAll,expect,test}from"bun:test";
import{mkdirSync,mkdtempSync,realpathSync,rmSync,symlinkSync,writeFileSync}from"node:fs";
import{readdir}from"node:fs/promises";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{walkCargoToml,walkCargoTomlControlledV1,walkCargoTomlIndexedV1,manifestScopeDescendsV1}from"../../🟨️.mjs";
import{libraryBootstrap}from"../../../🟨️.mjs";
import{buildDirectoryIndexV1}from"../../../📇️directory-index/🟨️.mjs";

const roots:string[]=[];afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
test("the indexed manifest scope equals the walked one and reads nothing",async()=>{
 await libraryBootstrap;
 const root=mkdtempSync(join(realpathSync(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir()),"indexed-manifests-"));roots.push(root);
 for(const path of["a/b","a/c/d","🧰️x/🦀️y","node_modules/z","target/debug","compose/k","temp/compose/k",".🧬semio/s","✏️s/e"]){mkdirSync(join(root,path),{recursive:true});writeFileSync(join(root,path,"Cargo.toml"),"");}
 writeFileSync(join(root,"Cargo.toml"),"");symlinkSync(join(root,"a"),join(root,"linked"));
 const reads:string[]=[],index=await buildDirectoryIndexV1({root,descend:manifestScopeDescendsV1,readDirectory:async path=>{reads.push(path);return readdir(path,{withFileTypes:true}) as never;}});
 const walked=walkCargoToml(root);reads.length=0;
 const indexed=walkCargoTomlIndexedV1(index),controlled=await walkCargoTomlControlledV1(root,{check(){},async advance(){}},index);
 expect(indexed).toEqual(walked);expect(controlled).toEqual(walked);expect(reads.length).toBe(0);
 expect(walked).toEqual(expect.arrayContaining(["Cargo.toml","a/b/Cargo.toml","a/c/d/Cargo.toml","🧰️x/🦀️y/Cargo.toml","✏️s/e/Cargo.toml"]));
 expect(walked.some(path=>/node_modules|target|compose|semio|linked/u.test(path))).toBe(false);
},60000);
