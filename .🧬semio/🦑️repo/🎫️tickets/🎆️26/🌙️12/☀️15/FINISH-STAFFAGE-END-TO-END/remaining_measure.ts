import {readFileSync,existsSync} from "node:fs";
import {measureAsset} from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts";
import {DEFAULT_PRINT_PROFILE,measureSuitability} from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🖨️representation/🟦️.ts";
const read = path=>JSON.parse(readFileSync(path,"utf8"));
for(const slug of process.argv.slice(2)){
const file=Array.from(new Bun.Glob('🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/*/*'+slug+'/🔣️.json').scanSync())[0]
const {asset}=read(file)
const {violations}=measureSuitability(asset,asset.representations[500],500,DEFAULT_PRINT_PROFILE);
const {views}=measureAsset(asset,500);
console.log(slug,JSON.stringify(violations),...["elevation","front","plan"].map(v=>[views[v].iou,views[v].precision,views[v].recall].map(x=>x.toFixed(5)).join('/')))
}
