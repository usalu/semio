import{expect,test}from"bun:test";
import{mkdirSync,mkdtempSync,writeFileSync}from"node:fs";
import{join}from"node:path";
import{repositoryExactCargoSourceV1}from"../../🟦️.ts";
const base=process.env.SEMIO_TEST_ARTIFACT_DIR!,groups=[{package:"lawpkg",target:{kind:"test" as const,name:"law"},laws:["a"]}];
const put=(root:string,path:string,text:string)=>{mkdirSync(join(root,path,".."),{recursive:true});writeFileSync(join(root,path),text);};
const workspace=(root:string,member:string)=>{put(root,"Cargo.toml",`[workspace]\nresolver="2"\nmembers=["${member}"]\n[workspace.metadata.semio.repository]\nschema-version=1\nowner-manifests=["*/Cargo.toml"]\nmember-manifests=["${member}/Cargo.toml"]\nexclude-patterns=[]\n`);put(root,`${member}/Cargo.toml`,`[package]\nname="${member}"\nversion="0.0.0"\n[lib]\npath="lib.rs"\n`);put(root,`${member}/lib.rs`,"");return root;};
const fixture=()=>{const dir=mkdtempSync(join(base,"cut-")),cut=workspace(join(dir,"cut"),"lawpkg"),origin=workspace(join(dir,"origin"),"drifted");return{cut,origin};};
const options=(cut:string,more:object={})=>({cwd:cut,sourceRoot:cut,groups,...more});
test("neutral retained exact laws read the cut manifests while the live origin has drifted",()=>{
 const{cut,origin}=fixture(),law=repositoryExactCargoSourceV1(origin,options(cut));
 expect(law.source).toBe(cut);expect(law.snapshot).toBe(true);expect(law.manifestPaths.lawpkg).toBe(join(cut,"lawpkg/Cargo.toml"));
 expect(()=>repositoryExactCargoSourceV1(origin,{cwd:origin,groups})).toThrow("Unknown current repository Cargo package");
});
test("neutral retained exact laws without a cut keep the live workspace",()=>{
 const{cut}=fixture(),law=repositoryExactCargoSourceV1(cut,{cwd:cut,groups});expect(law.snapshot).toBe(false);expect(law.manifestPaths.lawpkg).toBe(join(cut,"lawpkg/Cargo.toml"));
});
test("neutral retained exact laws refuse tampered cut selections",()=>{
 const{cut,origin}=fixture();
 expect(()=>repositoryExactCargoSourceV1(origin,options(cut,{cwd:origin}))).toThrow("absolute cut");
 expect(()=>repositoryExactCargoSourceV1(origin,options("relative/cut"))).toThrow("absolute cut");
 expect(()=>repositoryExactCargoSourceV1(origin,options(cut,{manifestPaths:{lawpkg:join(origin,"drifted/Cargo.toml")}}))).toThrow("inside the cut");
 expect(()=>repositoryExactCargoSourceV1(origin,options(cut,{groups:[{...groups[0]!,package:"drifted"}]}))).toThrow("Unknown current repository Cargo package");
});
