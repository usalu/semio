/** 🔭️ A catalog scan limited to the publication package roots finds exactly the packages a whole-workspace scan finds below them, and never walks beside them. */
import {afterEach,beforeEach,expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {discoverCatalogPackages,loadCatalogTaxonomy,registryCatalogInputView} from "../../../../../../🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/📇️inventory/🟦️.ts";
import {pathLeadsToRoots} from "../../../../../../🦑️repo/🔨️modules/📚️library/🔍️discovery/🔭️repository-scan/🟦️.ts";

let root="";
const manifest='[package]\nname = "a"\nversion = "0.0.0"\n\n[package.metadata.semio]\nrole = "library"\n';
const write=(path:string,text:string)=>{mkdirSync(join(root,path.slice(0,path.lastIndexOf("/"))),{recursive:true});writeFileSync(join(root,path),text);};
beforeEach(()=>{root=mkdtempSync(join(tmpdir(),"scoped-scan-"));});
afterEach(()=>rmSync(root,{recursive:true,force:true}));

test("a path leads to a root when it is the root, below it or one of its ancestors",()=>{
  const roots=["✏️s/🔌️plugins","🌎️hub/🧩️compositions"];
  for(const path of ["","✏️s","✏️s/🔌️plugins","✏️s/🔌️plugins/🪵️sourcing","🌎️hub","🌎️hub/🧩️compositions/x"])expect(pathLeadsToRoots(path,roots)).toBe(true);
  for(const path of ["✏️s/🧑‍💻dev","🌎️hubx","🧰️framework","✏️s/🔌️pluginsx"])expect(pathLeadsToRoots(path,roots)).toBe(false);
});

test("the scoped scan equals the whole scan filtered to the roots and records fewer directories",()=>{
  const taxonomy=loadCatalogTaxonomy();
  write("✏️s/🔌️plugins/🪵️a/📦️packages/🦀️rust/Cargo.toml",manifest);
  write("✏️s/🧑‍💻other/🪵️b/📦️packages/🦀️rust/Cargo.toml",manifest);
  const listed=(roots?:readonly string[])=>{const seen:string[]=[],inner=registryCatalogInputView(root,taxonomy),view={...inner,entries:(path:string)=>(seen.push(path),inner.entries(path))};return {seen,packages:discoverCatalogPackages(root,taxonomy,view,roots).map(row=>row.manifestPath)};};
  const whole=listed(),scoped=listed(["✏️s/🔌️plugins"]);
  expect(scoped.packages).toEqual(whole.packages.filter(path=>path.startsWith("✏️s/🔌️plugins/")));
  expect(scoped.packages.length).toBeGreaterThan(0);
  expect(whole.seen.some(path=>path.startsWith("✏️s/🧑‍💻other"))).toBe(true);
  expect(scoped.seen.some(path=>path.startsWith("✏️s/🧑‍💻other"))).toBe(false);
});
