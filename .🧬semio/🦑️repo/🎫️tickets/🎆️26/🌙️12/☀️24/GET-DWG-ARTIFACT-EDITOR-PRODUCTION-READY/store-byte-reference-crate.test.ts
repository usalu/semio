import {test, expect} from "bun:test";
import {parse} from "smol-toml";
import fixture from "./store-byte-reference-crate.json" with {type:"json"};
const replication="🧰️framework/🔨️modules/📡️replication/📦️packages/🦀️rust/";
test("Cargo crate name and actual archive signatures agree",async()=>{
 const manifest=await Bun.file(replication+"Cargo.toml").text();
 const native=Bun.TOML.parse(manifest) as any, independent=parse(manifest) as any;
 expect(native.package.name).toBe(fixture.package);
 expect(independent.package.name).toBe(fixture.package);
 expect(native.lib.name).toBe(fixture.lib);
 expect(independent.lib.name).toBe(fixture.lib);
 const facade=await Bun.file(replication+"🦀️.rs").text();
 expect(facade).toMatch(/pub use semio_framework_replication_mutation::\{[^}]*\bByteReference\b/s);
 const sprRoot="🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/";
 const sprManifest=await Bun.file(sprRoot+"📦️packages/🦀️rust/Cargo.toml").text();
 expect((Bun.TOML.parse(sprManifest) as any).package.name).toBe("semio-os-spr");
 expect((parse(sprManifest) as any).dependencies[fixture.package]).toEqual({workspace:true});
 expect(await Bun.file(sprRoot+"🦀️.rs").text()).toMatch(/pub use protocol::\{[^}]*\bByteReference\b/s);
 for(const owner of fixture.owners){
  const text=await Bun.file(owner.manifest).text(), a=Bun.TOML.parse(text) as any, b=parse(text) as any;
  expect(a.dependencies[fixture.package]).toEqual({workspace:true});
  expect(b.dependencies[fixture.package]).toEqual({workspace:true});
  const source=await Bun.file(owner.source).text();
  const direct=source.includes(fixture.lib+"::"+fixture.symbol);
  const facade=source.includes("semio_os_spr::"+fixture.symbol);
  expect(direct || facade).toBe(true);
  if(facade){
   expect(a.dependencies["semio-os-spr"]?.path).toBeTruthy();
   expect(b.dependencies["semio-os-spr"]?.path).toBe(a.dependencies["semio-os-spr"]?.path);
  }
  expect(source).not.toContain("semio_framework_replication::"+fixture.symbol);
 }
});
