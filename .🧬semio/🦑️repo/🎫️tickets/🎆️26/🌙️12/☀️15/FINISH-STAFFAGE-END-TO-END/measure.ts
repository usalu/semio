import {readFileSync,existsSync} from "node:fs";
import {measureAsset} from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts";
import {DEFAULT_PRINT_PROFILE,measureSuitability} from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🖨️representation/🟦️.ts";
const read = path=>JSON.parse(readFileSync(path,"utf8"));
const home = import.meta.dirname;
const completed = new Set(existsSync(process.argv[2]) ? readFileSync(process.argv[2],"utf8").split("\n").map(line=>line.split(" ")[0]):[]);
for(const {cat,slug,missing} of Object.values(read(home+"/🗂️batches.json")).flat()){
  const {asset}=read("🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/"+cat+"/"+slug+"/🔣️.json");
  for(const k of missing){
    const key=slug+"/"+k;
    if(completed.has(key))continue;
    const {violations}=measureSuitability(asset,asset.representations[k],Number(k),DEFAULT_PRINT_PROFILE);
    const {views}=measureAsset(asset,Number(k));
    console.log(key,violations.length,...["elevation","front","plan"].map(v=>views[v].iou.toFixed(5)),JSON.stringify(violations.slice(0,2)));
  }
}
