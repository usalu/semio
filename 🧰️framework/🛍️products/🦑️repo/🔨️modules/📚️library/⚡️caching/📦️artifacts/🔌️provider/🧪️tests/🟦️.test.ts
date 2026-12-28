import {test,expect} from "bun:test";
import {stageTreePublicationsV1} from "../🟦️.ts";
import {runtimeAssetStageTrees} from "../../../../../../../../🔨️modules/🖼️canvas/🔌️runtime-assets/🚚️staging/🟦️.ts";
import {resolve} from "node:path";
test("seven Canvas trees forward each publication independently and propagate failure",async()=>{
 const trees=runtimeAssetStageTrees(resolve("fixture-products"),"release").filter(x=>x.files.length),seen:any[]=[],proofs:any[]=[];
 const stage=async(tree:any,onPublished:any)=>{const generation={path:tree.root,owner:tree.owner,files:[]},proof={};proofs.push(proof);await onPublished?.(generation,proof)};
 await stageTreePublicationsV1(trees,stage,async(generation,proof)=>{seen.push([generation.path,generation.owner,proof])});
 expect(trees.length).toBe(7);expect(seen.map(x=>x[0])).toEqual(trees.map(x=>x.root));expect(new Set(seen.map(x=>x[0])).size).toBe(7);expect(new Set(seen.map(x=>x[1])).size).toBe(2);expect(seen.map(x=>x[2])).toEqual(proofs);
 let count=0;await expect(stageTreePublicationsV1(trees,stage,async()=>{if(++count===3)throw Error("rejected")})).rejects.toThrow("rejected");expect(count).toBe(3);
 await stageTreePublicationsV1(trees,stage);
});
