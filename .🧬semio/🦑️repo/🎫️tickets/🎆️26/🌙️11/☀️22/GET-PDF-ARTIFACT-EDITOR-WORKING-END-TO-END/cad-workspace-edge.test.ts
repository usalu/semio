import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {join,resolve} from "node:path";
import fixture from "./cad-workspace-edge.json" with {type:"json"};
const root=process.env.CAD_TEST_ROOT??process.cwd();
const read=(path:string)=>Bun.TOML.parse(readFileSync(path,"utf8")) as any;
test("CAD consumer inherits its actual spatial package and both selected locks",()=>{
 const dir=join(root,fixture.workspace),workspace=read(join(dir,"Cargo.toml")).workspace,consumer=read(join(dir,fixture.consumer));
 expect(consumer.dependencies[fixture.package]).toEqual({workspace:true});
 const edge=workspace.dependencies[fixture.package];expect(edge).toBeDefined();
 expect(workspace.members).toContain(edge.path);
 expect(read(resolve(dir,edge.path,"Cargo.toml")).package.name).toBe(fixture.package);
 for(const path of [join(dir,"Cargo.lock"),join(root,fixture.hubLock)]){
  const packages=read(path).package as any[],parent=packages.filter(row=>row.name===fixture.parent),dependency=packages.filter(row=>row.name===fixture.package);
  expect(parent.length).toBe(1);expect(dependency.length).toBe(1);expect(parent[0].dependencies).toContain(fixture.package);
 }
});
