from pathlib import Path
from difflib import unified_diff
import json
root = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library")
profile = root / "🏗️build/🎚️mode/🦀️profile"
schema = profile / "🧬️schema/🔣️.json"
policy = profile / "🟦️.ts"
planner = root / "⚡️caching/🦀️cargo/🟦️.ts"
tests = profile / "🧪️tests/🪶️regular-wasi-lean/🟦️.ts"
fixture = profile / "🧪️tests/🪶️regular-wasi-lean/🔣️.json"
new_fixture = profile / "🧪️tests/🪶️regular-wasi-lean/🔣️prototype-local.json"
ticket = Path(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END")
updates = {}
s = schema.read_text()
a = '          "prototype": {\n            "default": "thin",\n            "lean": ['
b = '          "prototype": {\n            "default": "thin",\n            "local": ["semio-hub-remodel-component"],\n            "lean": ['
assert s.count(a) == 1
s = s.replace(a,b)
a = '          "component-lean": {'
b = '          "component-local": {\n            "optLevel": "s",\n            "debug": 0,\n            "codegenUnits": 16,\n            "incremental": false,\n            "lto": false\n          },\n          "component-lean": {'
assert s.count(a) == 1
updates[schema] = s.replace(a,b)
s = policy.read_text()
a = 'const cargoProfileRoleV1='
b = '/** 🪶 Selects only authored prototype components requiring local ThinLTO. */\nexport function usesLocalCargoComponentProfileV1(mode:CargoProfilePolicyRequestV1["mode"],name:string):boolean{return mode==="prototype"&&(protocol.componentLinks.prototype.local as readonly string[]).includes(name);}\n\nconst cargoProfileRoleV1='
assert s.count(a) == 1
s = s.replace(a,b)
a = ' return lean||browserLean?"component-lean":(request.mode+"-"+targetRole) as keyof typeof protocol.settings;'
b = ' const local=role==="component"&&request.target==="wasm32-wasip2"&&request.compositions?.length===1&&usesLocalCargoComponentProfileV1(request.mode,request.compositions[0]!);\n  return local?"component-local":lean||browserLean?"component-lean":(request.mode+"-"+targetRole) as keyof typeof protocol.settings;'
assert s.count(a) == 1
updates[policy] = s.replace(a,b)
s = planner.read_text()
a = 'import { usesLeanCargoComponentProfileV1 }'
b = 'import { usesLeanCargoComponentProfileV1, usesLocalCargoComponentProfileV1 }'
assert s.count(a) == 1
s = s.replace(a,b)
a = '''      return parts.flatMap((part,index)=>part.length?[{
        id: (lean ? `${id}-lean` : id)+(selected.length?`-g${index}`:""), manifest: workspace.manifest,
        packages: part.map(name => ({ name, manifest: workspace.manifests[name]! })),
        target: "wasm32-wasip2", profile,
      }]:[]);'''
b = '''      return parts.flatMap((part,index)=>{
        const base=(lean ? `${id}-lean` : id)+(selected.length?`-g${index}`:"");
        const ordinary=part.filter(name=>!usesLocalCargoComponentProfileV1(mode,name));
        const local=part.filter(name=>usesLocalCargoComponentProfileV1(mode,name));
        const groups=[ordinary,...local.map(name=>[name])];
        return groups.flatMap((names,split)=>names.length?[{
          id:base+(split?`-local-${split}`:""), manifest:workspace.manifest,
          packages:names.map(name=>({name,manifest:workspace.manifests[name]!})),
          target:"wasm32-wasip2",profile,
        }]:[]);
      });'''
assert s.count(a) == 1
updates[planner] = s.replace(a,b)
s = fixture.read_text()
start = s.index('  "prototypeThin": [')
end = s.index("  ],",start)
section = s[start:end]
a = '    "semio-hub-remodel-component",\n'
assert section.count(a) == 1
updates[fixture] = s[:start] + section.replace(a,"") + s[end:]
s = tests.read_text()
a = 'import {planCargoProfilePolicyV1,renderCargoProfileConfigurationV1,usesLeanCargoComponentProfileV1} from "../../🟦️.ts";'
b = 'import {planCargoProfilePolicyV1,renderCargoProfileConfigurationV1,selectedCargoProfileCompositionsV1,usesLeanCargoComponentProfileV1} from "../../🟦️.ts";'
assert s.count(a) == 1
s = s.replace(a,b)
a = 'import fixture from "./🔣️.json" with {type:"json"};'
b = a + '\nimport localCases from "./🔣️prototype-local.json" with {type:"json"};'
assert s.count(a) == 1
s = s.replace(a,b)
a = '   const oracle=db.query("select case when exists(select 1 from prototype where name = ?1) then \'off\' else \'thin\' end lto").get(name) as {lto:string};\n   expect<unknown>(planCargoProfilePolicyV1(request("prototype",[name]),owner).target.lto,name).toBe(oracle.lto);'
b = '   const oracle=db.query("select case when ?1=?2 then \'local\' when exists(select 1 from prototype where name = ?1) then \'off\' else \'thin\' end lto").get(name,localCases.package) as {lto:string};\n   expect<unknown>(planCargoProfilePolicyV1(request("prototype",[name]),owner).target.lto,name).toBe(oracle.lto==="local"?false:oracle.lto);'
assert s.count(a) == 1
s = s.replace(a,b)
s += '''

test("prototype local LTO selects only the exact Remodel component and splits mixed passes",()=>{
 const db=new Database(":memory:");try{
  for(const row of localCases.cases){
   const selected=selectedCargoProfileCompositionsV1(row.args),oracle=db.query("select case when json_array_length(?1)=1 and json_extract(?1,\\'$[0]\\')=?2 then 1 else 0 end local").get(JSON.stringify(selected??[]),localCases.package) as {local:number};
   expect(selected??null,row.name).toEqual(row.selected);
   expect(row.lto,row.name).toBe(oracle.local?false:"thin");
   for(const producer of ["artifact","wasm-component"]){const input={version:1,mode:"prototype",target:fixture.target,producer,operation:"build",...(selected?{compositions:selected}:{})},rendered=renderCargoProfileConfigurationV1(input,fixture.owner,"repository"),document=rendered.selectors.join("\\n");expect(rendered.plan.target.lto,row.name).toBe(row.lto);expect(TOML.parse(document)).toEqual(Bun.TOML.parse(document));expect((TOML.parse(document) as {profile:{prototype:{lto:unknown}}}).profile.prototype.lto).toBe(row.lto);}
  }
  const names=[localCases.package,localCases.other],root=import.meta.dir,manifest=join(root,"hub","Cargo.toml"),workspace={manifest,packages:names,manifests:Object.fromEntries(names.map(name=>[name,join(root,"hub",name,"Cargo.toml")])),pluginIds:Object.fromEntries(names.map(name=>[name,name]))};
  const {passes}=componentPassPlanV1(root,undefined,"prototype",[workspace],[{workspace:"hub/Cargo.toml",mode:"prototype",lean:false,members:names}]);
  expect(passes.map(pass=>pass.packages.map(row=>row.name)).sort()).toEqual(names.map(name=>[name]).sort());
  for(const pass of passes){const selected=pass.packages.map(row=>row.name),plan=planCargoProfilePolicyV1(request("prototype",selected),owner);expect(plan.target.lto).toBe(selected[0]===localCases.package?false:"thin");}
 }finally{db.close();}
});
'''
updates[tests]=s
updates[new_fixture]=(ticket/"🧪️profile-local-cases.json").read_text()
json.loads(updates[schema]);json.loads(updates[fixture]);json.loads(updates[new_fixture])
out=ticket/"🗑️generated/profile-local-candidate.patch"
diff="".join("".join(unified_diff((path.read_text() if path.exists() else "").splitlines(keepends=True),after.splitlines(keepends=True),fromfile=str(path) if path.exists() else "/dev/null",tofile=str(path))) for path,after in updates.items())
out.write_text(diff)
print("Prepared",len(updates),"candidate files; production unchanged ->",out)
