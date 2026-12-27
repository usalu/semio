import {expect,test} from "bun:test";
import {readdirSync} from "node:fs";
import {resolve} from "node:path";
import {admitCompositionContributionV1} from "../../📋️contract/🟦️.ts";
import * as toml from "@iarna/toml";
const root=resolve(import.meta.dir,"../../../../../..");
const hub=resolve(root,"🌎️hub/🧩️compositions/🗄️stdio");
const artifacts=resolve(root,"✏️s/🔌️plugins/🗄️stdio/🗿️artifacts");
const read=(path:string)=>Bun.file(path).text();
const rows=async()=>Promise.all(readdirSync(artifacts,{withFileTypes:true}).filter(entry=>entry.isDirectory()).map(async entry=>{const file=Bun.file(resolve(artifacts,entry.name,"🧩️composition/🔣️.json"));return await file.exists()?admitCompositionContributionV1(JSON.parse(await file.text())):undefined;})).then(all=>all.filter(row=>row!==undefined));
test("every runtime-hosted artifact is a definition-only catalog contribution and its host hosts the runtime with its own catalog topic",async()=>{
 const hosted=(await rows()).filter(row=>row.runtimeHost!==undefined);
 for(const [artifact,owner] of [["avi","stdio-video"],["ifc","stdio-bim"],["mp4","stdio-video"],["semio","stdio-semio"]]) expect(hosted.some(row=>row.artifact===artifact&&row.runtimeHost===owner)).toBe(true);
 const catalog=await read(resolve(hub,"🤖️generated/🧩️composition/🦀️.rs"));
 const hosts=catalog.match(/fn selected_runtime_hosts\(\)[^\n]*/)![0];
 const selected=catalog.match(/fn selected_contributions\(\)[^\n]*/)![0];
 const runtime=catalog.match(/fn selected_runtime_contributions\(\)[^\n]*/)![0];
 const owners=JSON.parse(await read(resolve(hub,"🧩️composition/🔣️.json"))).owners;
 for(const row of hosted){
  const crate=row.package.replaceAll("-","_"),catalogCrate=(row.catalogPackage??row.package).replaceAll("-","_");
  expect(hosts).toContain(`(${JSON.stringify(row.artifact)}, ${JSON.stringify(row.runtimeHost)})`);
  expect(selected).toContain(`definition_only_assembly(${JSON.stringify(row.artifact)}, ${crate}::definition()?)`);
  expect(selected).not.toContain(catalogCrate+"::contribution()");
  expect(runtime).toContain(catalogCrate+"::contribution()");
  const owner=owners.find((owner:any)=>owner.id===row.runtimeHost);expect(owner.main).toBe(false);
  const plugin=await read(resolve(hub,owner.root));
  expect(plugin).toContain(`runtime_host_artifact(${catalogCrate}::assembly()?.into_runtime()?)`);
  expect(plugin).toContain(`hosted_artifact_catalog_contribution_for(${JSON.stringify(row.runtimeHost)}, ${JSON.stringify("semio:"+row.runtimeHost)}`);
  const catalogManifest=await read(resolve(hub,"🔌️plugin/📇️catalog/📦️packages/🦀️rust/Cargo.toml"));
  expect(catalogManifest).toContain(`${row.package} = { workspace = true }`);
 }
});
test("a runtime host must be a declared deployable owner that owns every app of the artifact",()=>{
 const row=JSON.parse(JSON.stringify({schema:"semio.stdio.composition-contribution/v1",artifact:"alpha",package:"neutral-alpha",order:0,selections:["full"],apps:[],nativeFactories:[],openTargets:[],catalogPackage:"neutral-alpha-catalog",symbolPackages:[],playgrounds:[],mutationDescriptors:[],mutationCoordinates:[]}));
 expect(admitCompositionContributionV1({...row,runtimeHost:"documents"}).runtimeHost).toBe("documents");
 expect(admitCompositionContributionV1({...row,runtimeHost:"documents",catalogPackage:null}).catalogPackage).toBeNull();
 expect(admitCompositionContributionV1({...row,runtimeHost:"documents",catalogPackage:null,nativeFactories:[{owner:"documents",factoryId:"f",definitionPath:"d",protocolPath:"p"}]}).nativeFactories[0].owner).toBe("documents");
 expect(()=>admitCompositionContributionV1({...row,runtimeHost:"documents",nativeFactories:[{owner:"other",factoryId:"f",definitionPath:"d",protocolPath:"p"}]})).toThrow();
 expect(()=>admitCompositionContributionV1({...row,runtimeHost:"Not A Host"})).toThrow();
});
test("hosted runtimes are native-only while definitions remain in the component roster",async()=>{
 const hosted=(await rows()).filter(row=>row.runtimeHost!==undefined);
 const source=await read(resolve(hub,"🔌️plugin/📇️catalog/📦️packages/🦀️rust/Cargo.toml"));
 const native=Bun.TOML.parse(source) as any;
 expect(native).toEqual(toml.parse(source));
 const dependencies=native.target['cfg(not(target_arch = "wasm32"))'].dependencies;
 expect(Object.keys(dependencies).sort()).toEqual(hosted.map(row=>row.catalogPackage??row.package).sort());
 for(const row of hosted){expect(native.dependencies[row.package]).toBeDefined();if(row.catalogPackage) expect(native.dependencies[row.catalogPackage]).toBeUndefined();}
 const generator=await read(resolve(hub,"🧩️composition/🟦️.ts"));
 expect(generator).toContain('#[cfg(not(target_arch = "wasm32"))]\\nfn selected_runtime_contributions()');
 const generated=await read(resolve(hub,"🤖️generated/🧩️composition/🦀️.rs"));
 expect(generated).toContain(`#[cfg(not(target_arch = "wasm32"))]\nfn selected_runtime_contributions()`);
 const api=await read(resolve(hub,"🔌️plugin/📇️catalog/🦀️.rs"));
 for(const name of ["runtime_registry","runtime_artifact_assemblies"])expect(api).toContain(`#[cfg(not(target_arch = "wasm32"))]\npub fn ${name}`);
});
