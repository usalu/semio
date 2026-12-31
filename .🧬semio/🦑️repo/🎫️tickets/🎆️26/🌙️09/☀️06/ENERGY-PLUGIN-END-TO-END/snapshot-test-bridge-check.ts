import {strict as assert} from "node:assert";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
const base=resolve("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model"),snapshot="🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot",read=(p:string)=>readFileSync(resolve(base,p),"utf8"),toml=(p:string)=>Bun.TOML.parse(read(p)) as any;
const tests=toml(snapshot+"/🧪️tests/📦️packages/🦀️rust/Cargo.toml"), bridge=toml(snapshot+"/🧬️original/🌉️bridge/📦️packages/🦀️rust/Cargo.toml"),workspace=toml("Cargo.toml"),lock=toml("Cargo.lock"),source=read(snapshot+"/🧪️tests/🔬️bestest-load/🦀️.rs"),name="semio-s-artifact-energy-model-snapshot-bridge",owner=tests.package.name;
assert.equal(bridge.package.name,name);assert.deepEqual(tests["dev-dependencies"][name],{workspace:true});assert.equal(tests.dependencies[name],undefined);assert.ok(workspace.workspace.dependencies[name]);assert.ok(source.includes("semio_s_artifact_energy_model_snapshot_bridge::receive_stepped::<EnergyModelSnapshot>"));
const packages=new Map<string,any>(lock.package.map((p:any)=>[p.name,p])),entry=packages.get(owner);assert.ok(entry);assert.equal(entry.dependencies.filter((p:string)=>p===name).length,1);
const reached=new Set<string>(),todo=[name];while(todo.length){const n=todo.pop()!;if(reached.has(n))continue;reached.add(n);const p=packages.get(n);assert.ok(p,`missing package ${n}`);for(const d of p.dependencies??[])todo.push(d.split(" ")[0]);}assert.equal(reached.has(owner),false);console.log(JSON.stringify({owner,bridge:name,scope:"dev-dependency",reachable:reached.size,cycle:false,lockEdges:1}));
