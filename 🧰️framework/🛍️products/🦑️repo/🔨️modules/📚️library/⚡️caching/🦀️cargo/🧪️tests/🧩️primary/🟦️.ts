import{expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{fileURLToPath}from"node:url";
import{tmpdir}from"node:os";
import{join}from"node:path";
import rawFixture from"./🔣️.json"with{type:"json"};
import{componentPassPlanV1}from"../../🟦️.ts";
const fixture={...rawFixture,groups:rawFixture.groups as readonly Readonly<{workspace:string;mode:"prototype"|"release";lean:boolean;members:readonly string[]}>[]};
const root=join(tmpdir(),"group-test"),workspaces=fixture.workspaces.map(w=>({...w,manifest:join(root,w.manifest),manifests:Object.fromEntries(Object.entries(w.manifests).map(([k,v])=>[k,join(root,v)]))}));
test("authored primary grouping partitions selected members and preserves the default",()=>{
 const run=spawnSync("python3",["-I",fileURLToPath(new URL("./🐍️.py",import.meta.url))],{input:JSON.stringify(fixture),encoding:"utf8"});expect(run.status,run.stderr).toBe(0);
 const oracle=JSON.parse(run.stdout);
 for(const [index,row] of fixture.cases.entries()){
  const groups="default"in row?undefined:fixture.groups;
  const plan=componentPassPlanV1(root,row.selected===null?undefined:new Set(row.selected),"release",workspaces,groups);
  const actual=plan.passes.map(pass=>pass.packages.map(p=>p.name));
  expect(actual,row.name).toEqual(row.expected);expect(actual,row.name).toEqual(oracle[index]);
  expect(new Set(plan.passes.map(pass=>pass.id)).size).toBe(plan.passes.length);
  if(row.name==="selected")expect(plan.passes.map(pass=>pass.id)).toEqual(["release-00-g0","release-00-g1"]);
 }
});
test("unknown, duplicate, wrong workspace or profile member is rejected",()=>{
 for(const groups of [[{...fixture.groups[0],members:["missing"]}],[fixture.groups[0],fixture.groups[0]],[{...fixture.groups[0],workspace:"else/Cargo.toml"}],[{...fixture.groups[0],lean:true}]])expect(()=>componentPassPlanV1(root,undefined,"release",workspaces,groups,true)).toThrow();
});

test("a filtered-out assigned group does not renumber the remaining primary pass",()=>{
 const plan=componentPassPlanV1(root,new Set(["b"]),"release",workspaces,fixture.groups);
 expect(plan.passes.map(pass=>pass.id)).toEqual(["release-00-g1"]);
});

test("a restricted inventory ignores assignments belonging to other workspaces without hiding duplicate assignments",()=>{
 const other={workspace:"other/Cargo.toml",mode:"release" as const,lean:false,members:["x"]};
 const second={manifest:join(root,other.workspace),packages:["x"],manifests:{x:join(root,"other/x/Cargo.toml")},pluginIds:{x:"x"}};
 expect(componentPassPlanV1(root,undefined,"release",[...workspaces,second],[...fixture.groups,other],true).passes.flatMap(pass=>pass.packages.map(row=>row.name)).sort()).toEqual(["a","b","c","x"]);
 expect(componentPassPlanV1(root,undefined,"release",workspaces,[...fixture.groups,other]).passes).toHaveLength(2);
 expect(()=>componentPassPlanV1(root,undefined,"release",workspaces,[...fixture.groups,other],true)).toThrow();
 expect(()=>componentPassPlanV1(root,undefined,"release",workspaces,[other,other])).toThrow();
});
