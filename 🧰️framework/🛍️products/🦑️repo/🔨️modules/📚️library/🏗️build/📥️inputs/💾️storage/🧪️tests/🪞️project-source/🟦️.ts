/** 🪞️ Contract: a graph store entry point handed the project source of a held snapshot resolves to the original workspace inside the projection and never outside it, so no store, cache or publication is opened in the snapshot (cases in `./🔣️.json`, independent oracle `./🐍️.py`).
 * @see ../../🟨️.mjs `withBuildGraphProjectSourceV1` */
import{test,expect}from"bun:test";
import{join,resolve}from"node:path";
import{fileURLToPath}from"node:url";
import fixture from"./🔣️.json";
import{repositoryBuildGraphDataDirectoryV1,withBuildGraphProjectSourceV1}from"../../🟨️.mjs";

const here=fileURLToPath(new URL(".",import.meta.url)),oracle=JSON.parse(Bun.spawnSync(["python3","-I",join(here,"🐍️.py"),join(here,"🔣️.json")]).stdout.toString()) as {inside:Record<string,string>;outside:Record<string,string>};
const owner=(path:string)=>path.slice(0,path.indexOf("/.cache"));
const absolute=(path:string)=>resolve(path);

test("inside the projection the snapshot's project source names the stores of the original workspace, outside it names its own",async()=>{
 const workspace=absolute(fixture.workspace),source=absolute(fixture.source);
 for(const namespace of fixture.namespaces as ("inference"|"build-input-closures")[]){
  const outside=repositoryBuildGraphDataDirectoryV1(source,namespace),original=repositoryBuildGraphDataDirectoryV1(workspace,namespace);
  expect(owner(outside),namespace).toBe(absolute(oracle.outside[namespace]!));
  const inside=await withBuildGraphProjectSourceV1(workspace,source,async()=>repositoryBuildGraphDataDirectoryV1(source,namespace));
  expect(inside,namespace).toBe(original);expect(owner(inside),namespace).toBe(absolute(oracle.inside[namespace]!));
  expect(repositoryBuildGraphDataDirectoryV1(source,namespace),namespace+" after").toBe(outside);
 }
});

test("a projection needs two distinct absolute roots and never nests another snapshot",async()=>{
 for(const row of fixture.refused)expect(()=>withBuildGraphProjectSourceV1(row.workspace,row.source,async()=>0),row.id).toThrow("Distinct original workspace and project source root required");
 const workspace=absolute(fixture.workspace),source=absolute(fixture.source);
 await expect(withBuildGraphProjectSourceV1(workspace,source,()=>withBuildGraphProjectSourceV1(workspace,source,async()=>1))).resolves.toBe(1);
 await expect(withBuildGraphProjectSourceV1(workspace,source,async()=>withBuildGraphProjectSourceV1(workspace,absolute("/work/lanes/other"),async()=>1))).rejects.toThrow("Nested project source of another snapshot refused");
});
