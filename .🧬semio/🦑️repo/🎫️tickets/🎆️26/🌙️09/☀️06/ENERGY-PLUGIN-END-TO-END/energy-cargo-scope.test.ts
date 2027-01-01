import {expect,test} from "bun:test";
import {readFileSync,readdirSync} from "node:fs";
import {dirname,join} from "node:path";
import TOML from "@iarna/toml";
import Ajv from "ajv";
import law from "./energy-cargo-scope.fixture.json" with {type:"json"};
import schema from "./energy-cargo-scope.schema.json" with {type:"json"};

const energy="🌎️hub/🧩️compositions/🔋️energy",root=process.cwd();
const parse=(path:string)=>TOML.parse(readFileSync(join(root,path),"utf8")) as any;
const rustFiles=(path:string):string[]=>readdirSync(path,{withFileTypes:true}).flatMap(entry=>entry.isDirectory()?rustFiles(join(path,entry.name)):entry.isFile()&&entry.name.endsWith(".rs")?[join(path,entry.name)]:[]);

test("energy release component has no unnecessary XLSX edge",()=>{
 expect(new Ajv().validate(schema,law)).toBe(true);
 const owner=parse(energy+"/📦️packages/🦀️rust/Cargo.toml"),component=parse(energy+"/🧩️component/📦️packages/🦀️rust/Cargo.toml"),hub=parse("🌎️hub/Cargo.toml"),stdio=parse("🌎️hub/🧩️compositions/🗄️stdio/📦️packages/🦀️rust/Cargo.toml"),lock=parse("🌎️hub/Cargo.lock");
 expect(owner.package.name).toBe(law.composition);expect(component.package.name).toBe(law.component);expect(component.lib["crate-type"]).toContain(law.componentType);expect(law.profile).toBe("release");expect(component.dependencies[law.composition]).toBeDefined();expect(owner.dependencies[law.preserved]).toBeDefined();
 for(const source of rustFiles(join(root,energy)))expect(readFileSync(source,"utf8")).not.toMatch(/semio_s_artifact_stdio_xlsx|stdio[.:_-]xlsx/iu);
 const dependencyTables=(value:any):any[]=>value&&typeof value==="object"?Object.entries(value).flatMap(([key,child])=>key==="dependencies"||key==="dev-dependencies"||key==="build-dependencies"?[child]:dependencyTables(child)):[];
 for(const table of dependencyTables(owner)){expect(table[law.excluded]).toBeUndefined();for(const spec of Object.values(table) as any[])expect(spec?.package).not.toBe(law.excluded);}
 expect(hub.workspace.dependencies[law.excluded]).toBeDefined();expect(stdio.package.name).toBe(law.formatOwner);expect(dependencyTables(stdio).some(table=>table[law.excluded]!==undefined)).toBe(true);
 const packages=lock.package as {name:string;dependencies?:string[]}[],matching=(name:string)=>packages.filter(row=>row.name===name),deps=(name:string)=>matching(name).flatMap(row=>row.dependencies??[]).map(row=>row.split(" ")[0]!);
 expect(matching(law.composition)).toHaveLength(1);expect(deps(law.composition)).not.toContain(law.excluded);expect(deps(law.formatOwner)).toContain(law.excluded);expect(matching(law.excluded).length).toBeGreaterThan(0);
 const seen=new Set<string>(),queue=[law.component];while(queue.length){const name=queue.shift()!;if(seen.has(name))continue;seen.add(name);queue.push(...deps(name).filter(dep=>!seen.has(dep)));}expect(seen.has(law.excluded)).toBe(false);
});

test("the Hub resolves both Energy editor owners against their authoritative model package rows", () => {
  const model = "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model";
  const editor = join(model, "🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/Cargo.toml");
  const source = parse(editor), workspace = parse(join(model, "Cargo.toml")).workspace.dependencies;
  const modelLock = parse(join(model, "Cargo.lock")), hubLock = parse("🌎️hub/Cargo.lock");
  const names = [source.package.name + "-air-design", source.package.name + "-direct-reduce"];
  const unique = (lock: {package: {name: string; version: string; source?: string; dependencies: string[]}[]}, name: string) => {
    const matches = lock.package.filter(row => row.name === name && row.source === undefined);
    expect(matches).toHaveLength(1);
    return matches[0]!;
  };
  const editorRow = unique(hubLock, source.package.name);
  for (const name of names) {
    expect(editorRow.dependencies).toContain(name);
    const input = source.dependencies[name];
    const file = input.workspace
      ? join(model, workspace[name].path, "Cargo.toml")
      : join(dirname(editor), input.path, "Cargo.toml");
    const declared = parse(file);
    const member = unique(modelLock, name), published = unique(hubLock, name);
    expect(declared.package.name).toBe(name);
    expect(member.version).toBe(published.version);
    const runtime = Object.keys(declared.dependencies).sort();
    expect(Array.from(published.dependencies)).toEqual(runtime);
    for (const dependency of runtime) expect(unique(hubLock, dependency).version).toBe(unique(modelLock, dependency).version);
  }
});
