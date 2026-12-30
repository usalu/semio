import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {resolve} from "node:path";
import {runtimeAssetStageTrees} from "../🟦️.ts";
import canvas from "../../../📦️packages/🦀️rust/📋️project.json" with {type:"json"};
import assets from "../../../../🖼️assets/📦️packages/🟦️typescript/📋️project.json" with {type:"json"};
import fixture from "./source-authority.json" with {type:"json"};
test("Canvas input roster includes generated producer output",()=>{
 const trees=runtimeAssetStageTrees(resolve("products"),fixture.mode).filter(tree=>tree.files.length),source=trees.flatMap(tree=>tree.files.map(file=>file.source)),target=canvas.targets["stage-runtime-assets"],database=new Database(":memory:");
 try{expect(trees.length).toBe(fixture.totalTrees);expect(target.dependsOn).toContain(fixture.dependentTarget);expect(target.inputs).toContainEqual({dependentTasksOutputFiles:fixture.dependentPattern});expect(assets.targets.build.outputs.some(path=>path.endsWith(fixture.outputSuffix))).toBe(true);expect((database.query("select count(*) n from json_each(?1) where substr(value, -length(?2))=?2").get(JSON.stringify(source),fixture.generatedSuffix) as {n:number}).n).toBe(fixture.generatedTrees)}finally{database.close()}
});
