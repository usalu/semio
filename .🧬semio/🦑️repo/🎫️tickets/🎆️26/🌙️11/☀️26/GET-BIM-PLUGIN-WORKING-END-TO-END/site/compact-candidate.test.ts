import { afterEach, expect, test } from "bun:test";
import { mkdtempSync, mkdirSync, rmSync, writeFileSync, readFileSync, symlinkSync, existsSync } from "node:fs";
import { join, resolve } from "node:path";
import Ajv from "ajv";
import schema from "./compact-candidate.schema.json";
import vectors from "./compact-candidate.vectors.json";
import { writeCandidate, openCandidate } from "./compact-candidate.mjs";

const generated=resolve(import.meta.dir,"../🗑️generated");
mkdirSync(generated,{recursive:true});
const roots:string[]=[];
function fixture(){const dir=mkdtempSync(join(generated,"c-"));roots.push(dir);return dir;}
afterEach(()=>{for(const root of roots.splice(0))rmSync(root,{recursive:true,force:true});});
function candidate(dir:string){const root=dir+"-p";roots.push(root);return root;}
function sources(dir:string){return vectors.files.map((row,i)=>{const source=join(dir,`s${i}`);writeFileSync(source,row.text);return {path:row.path,source};});}
test("sealed candidate preserves canonical identity and exact bytes",async()=>{const d=fixture(), input=sources(d),root=candidate(d),progress:unknown[]=[];await writeCandidate(root,input,{onProgress:(x:unknown)=>progress.push(x)});const result=await openCandidate(root);expect(result.entries.map((x:any)=>x.path)).toEqual([...input.map(x=>x.path)].sort());for(const row of vectors.files){const got=result.entries.find((x:any)=>x.path===row.path);expect(got.sha256).toBe(row.sha256);expect(readFileSync(await result.resolve(row.path),"utf8")).toBe(row.text);}expect(progress.length).toBeGreaterThan(0);await expect(result.resolve("unknown")).rejects.toThrow();});
test("reject invalid and aliased names without sealing",async()=>{for(const name of vectors.invalid){const d=fixture(),root=candidate(d),[one]=sources(d);await expect(writeCandidate(root,[{...one,path:name}])).rejects.toThrow();expect(existsSync(root)).toBe(false);}const d=fixture(),root=candidate(d),[one]=sources(d);await expect(writeCandidate(root,[{...one,path:"A.txt"},{...one,path:"a.txt"}])).rejects.toThrow();expect(existsSync(root)).toBe(false);});
test("detect missing or changed objects and canonical manifest tampering",async()=>{for(const kind of ["missing","changed","manifest"]){const d=fixture(),root=candidate(d);await writeCandidate(root,sources(d));const manifest=JSON.parse(readFileSync(join(root,"manifest.json"),"utf8"));const object=join(root,"objects",manifest.entries[0].sha256);if(kind==="missing")rmSync(object);else if(kind==="changed")writeFileSync(object,"bad");else writeFileSync(join(root,"manifest.json"),JSON.stringify(manifest,null,2));await expect(openCandidate(root)).rejects.toThrow();}});
test("reject symlinks, overlength paths, cancellation and existing roots",async()=>{const d=fixture(),[one]=sources(d),link=join(d,"link");let linked=true;try{symlinkSync(one.source,link);}catch(error:any){if(!["EPERM","EACCES","ENOTSUP"].includes(error.code))throw error;linked=false;}if(linked)await expect(writeCandidate(candidate(d),[{...one,source:link}])).rejects.toThrow();await expect(writeCandidate(candidate(d),[one],{maxPathUnits:60})).rejects.toThrow();const controller=new AbortController();controller.abort();await expect(writeCandidate(candidate(d),[one],{signal:controller.signal})).rejects.toThrow();expect(existsSync(d+"-p")).toBe(false);await expect(writeCandidate(d,[one])).rejects.toThrow();});
test("lookup checks backing bytes again",async()=>{const d=fixture(),root=candidate(d);await writeCandidate(root,sources(d));const opened=await openCandidate(root),entry=opened.entries[0];writeFileSync(join(root,"objects",entry.sha256),"bad");await expect(opened.resolve(entry.path)).rejects.toThrow();});

test("buffer content, native seal and ancestor collisions",async()=>{const d=fixture(),root=candidate(d),seal=Buffer.from("seal");await writeCandidate(root,[{path:"asset",source:Buffer.from("bytes")}],{seal});expect(readFileSync(join(root,".semio-site.json"))).toEqual(seal);const view=await openCandidate(root);expect(readFileSync(await view.resolve("asset"),"utf8")).toBe("bytes");const other=fixture(),bad=candidate(other);await expect(writeCandidate(bad,[{path:"A/child",source:seal},{path:"a",source:seal}])).rejects.toThrow();expect(existsSync(bad)).toBe(false);});

test("pins the manifest and reads checked bytes",async()=>{const d=fixture(),root=candidate(d),written=await writeCandidate(root,[{path:"x",source:Buffer.from("ok")}]);await expect(openCandidate(root,{expectedManifestSha256:"0".repeat(64)})).rejects.toThrow();const view=await openCandidate(root,{expectedManifestSha256:written.manifestSha256});expect((await view.readFile("x")).toString()).toBe("ok");writeFileSync(view.backingPath("x"),"no");await expect(view.readFile("x")).rejects.toThrow();});

test("independent schema validates emitted manifest",async()=>{const d=fixture(),root=candidate(d);await writeCandidate(root,sources(d));const manifest=JSON.parse(readFileSync(join(root,"manifest.json"),"utf8"));const validate=new Ajv({strict:false}).compile(schema);expect(validate(manifest)).toBe(true);expect(validate({...manifest,unexpected:true})).toBe(false);});

test("duplicate bytes share one object and cancellation never seals",async()=>{const d=fixture(),root=candidate(d),data=Buffer.from("same");await writeCandidate(root,[{path:"a",source:data},{path:"b",source:data}]);const view=await openCandidate(root);expect(view.backingPath("a")).toBe(view.backingPath("b"));const other=fixture(),pending=candidate(other),controller=new AbortController();await expect(writeCandidate(pending,[{path:"x",source:data}],{signal:controller.signal,onProgress:()=>controller.abort()})).rejects.toThrow();expect(existsSync(pending)).toBe(false);});

test("expected input witness refuses drift before sealing",async()=>{const d=fixture(),root=candidate(d),[entry]=sources(d);await expect(writeCandidate(root,[{...entry,expectedSha256:"0".repeat(64),expectedBytes:12}])).rejects.toThrow();expect(existsSync(root)).toBe(false);const root2=candidate(fixture());await writeCandidate(root2,[{...entry,expectedSha256:vectors.files[0].sha256,expectedBytes:12}]);expect((await openCandidate(root2)).entries[0].bytes).toBe(12);});

test("held descriptor and atomic checked copy",async()=>{const d=fixture(),root=candidate(d),data=Buffer.alloc(140000,27);await writeCandidate(root,[{path:"asset",source:data}]);const view=await openCandidate(root),held=await view.openFile("asset");try{const bytes=Buffer.alloc(5);await held.handle.read(bytes,0,5,0);expect(bytes).toEqual(data.subarray(0,5));expect(held.bytes).toBe(data.length);}finally{await held.handle.close();}const output=join(d,"asset");expect((await view.copyFileTo("asset",output,{root:d})).bytes).toBe(data.length);expect(readFileSync(output)).toEqual(data);await expect(view.copyFileTo("asset",output,{root:d})).rejects.toThrow();await expect(view.copyFileTo("asset",join(d,"..","escape"),{root:d})).rejects.toThrow();});
test("growth during held verification and copy is rejected",async()=>{for(const phase of ["open","copy"]){const d=fixture(),root=candidate(d),data=Buffer.alloc(140000,7);await writeCandidate(root,[{path:"asset",source:data}]);let object="",changed=false;const options=phase==="open"?{onProgress:({bytes}:any)=>{if(object&&!changed&&bytes>0){changed=true;writeFileSync(object,Buffer.alloc(150000,1));}}}:{};const view=await openCandidate(root,options);object=view.backingPath("asset");if(phase==="open")await expect(view.openFile("asset")).rejects.toThrow();else{const output=join(d,"asset");await expect(view.copyFileTo("asset",output,{root:d,onProgress:()=>{if(!changed){changed=true;writeFileSync(object,Buffer.alloc(150000,1));}}})).rejects.toThrow();expect(existsSync(output)).toBe(false);}}});

test("verifies shared backing bytes once during inventory scan", async () => {
  const d = fixture(), root = candidate(d), source = Buffer.alloc(140000, 9);
  await writeCandidate(root, [{ path: "a", source }, { path: "b", source }]);
  const hashedPaths = new Set<string>(), completed: string[] = [];
  const view = await openCandidate(root, {
    onProgress({ bytes, path }: { bytes?: number; path: string }) {
      if (bytes === undefined) completed.push(path);
      else hashedPaths.add(path);
    },
  });
  expect([...hashedPaths]).toEqual(["a"]);
  expect(completed).toEqual(["a", "b"]);
  expect(await view.readFile("b")).toEqual(source);
});

test("refuses a shared object changed between logical inventory rows", async () => {
  const d = fixture(), root = candidate(d), source = Buffer.from("same");
  await writeCandidate(root, [{ path: "a", source }, { path: "b", source }]);
  const view = await openCandidate(root);
  await expect(openCandidate(root, {
    onProgress({ bytes, path }: { bytes?: number; path: string }) {
      if (bytes === undefined && path === "a") writeFileSync(view.backingPath("a"), "changed");
    },
  })).rejects.toThrow("Candidate object mismatch");
});
