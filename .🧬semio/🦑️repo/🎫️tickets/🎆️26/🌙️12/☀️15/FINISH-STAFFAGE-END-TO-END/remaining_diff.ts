import {readFileSync,existsSync} from "node:fs";
import {measureAsset, Mask} from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts";
import {DEFAULT_PRINT_PROFILE,measureSuitability} from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🖨️representation/🟦️.ts";
const read = path=>JSON.parse(readFileSync(path,"utf8"));
for(const slug of process.argv.slice(2)){
const file=Array.from(new Bun.Glob('🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/*/*'+slug+'/🔣️.json').scanSync())[0]
const {asset}=read(file)
const k=slug==="used-microwave-oven"?200:500
const {violations}=measureSuitability(asset,asset.representations[k],k,DEFAULT_PRINT_PROFILE);
const {views}=measureAsset(asset,k);
console.log(slug,JSON.stringify(violations),...["elevation","front","plan"].map(v=>[views[v].iou,views[v].precision,views[v].recall].map(x=>x.toFixed(5)).join('/')))
for(const v of ['elevation','plan']){
const view=views[v];console.log(view.box)
for(const side of ['reference','filled']){
const m=new Mask({minX:-.1,maxX:.25,minY:-.65,maxY:.75},.001)
for(const p of view[side])m.fill(p)
let last=''
for(let y=0;y<m.height;y++){
let runs=[]
for(let x=0;x<m.width;x++)if(!!m.cells[y*m.width+x]!==!!m.cells[y*m.width+x-1])runs.push(x-100)
if(runs.join()!=last){console.log(side,y-650,runs.join());last=runs.join()}
}
}
}
}
