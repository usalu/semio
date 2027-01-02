import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {createRequire} from "node:module";

const root=process.cwd();
const draw="✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any";
const load=(path:string)=>import(pathToFileURL(resolve(root,path)).href);
const require=createRequire(resolve(root,`${draw}/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/🎨️svg/🔖️1.1/✳️any/📄️document/🧪️tests/🔬️unit/🟦️.ts`));
const {DOMParser}=require("@xmldom/xmldom"),sharp=require("sharp");
const [{SvgImportJob},{SvgWriteJob},{AssetPixelsJob},{drawingNumbers},{drawingTransformToMatrix},{multiply},{RetainedWorkLedger},{consumeRetainedProgress,remainingRetainedGrant}]=await Promise.all([
 load(`${draw}/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/🎨️svg/🔖️1.1/✳️any/📄️document/🟦️.ts`),
 load(`${draw}/🚪️io/📤️export/🧵️serializers/🗿️artifacts/🎨️svg/🔖️1.1/✳️any/🧵️write/🟦️.ts`),
 load(`${draw}/🧬️schema/🖼️picture-pixels/🟦️.ts`),
 load(`${draw}/🧪️tests/🧫️fixtures/🟦️.ts`),
 load(`${draw}/🧬️schema/🧮️geometry/↗️affine/🟦️.ts`),
 load(`${draw}/🧬️schema/🧮️geometry/🟦️.ts`),
 load("🧰️framework/🔨️modules/🌱️value/📋️list/🔗️persistent/🎟️work/🟦️.ts"),
 load("🧰️framework/🔨️modules/🧵️job/⏱️budget/🟨️.js"),
]);
const row=JSON.parse(readFileSync(new URL("./pattern-opacity-oracle.json",import.meta.url),"utf8"));
Reflect.set(globalThis,"DOMParser",DOMParser);
const job=new SvgImportJob(row.source,"pattern-opacity");while(!job.step(16).done){}const dropped=job.dropped(),document=job.take();
const nodes:any[]=[];
function walk(layers:any[],parent:number[],groups:any[]){for(const layer of layers){const transform=multiply(parent,drawingTransformToMatrix(drawingNumbers(layer.transform)));if(layer.kind==="group"){const opacity=drawingNumbers(layer.opacity),next=opacity!==1||layer.blendMode!=="normal"||layer.isolation?[...groups,{id:layer.id,opacity,blendMode:layer.blendMode}]:groups;walk(layer.children,transform,next);}else{assert.equal(layer.kind,"path");const a=drawingNumbers(layer.attributes);nodes.push({id:layer.id,sourcePath:[nodes.length],lockedAncestors:0,transform,visible:layer.visible,opacity:drawingNumbers(layer.opacity),blendMode:layer.blendMode,groups,content:{kind:"path",segments:drawingNumbers(layer.segments),fillRule:a.fillRule,fill:a.fill??null,stroke:a.stroke??null}});}}}
walk(document.layers,[1,0,0,1,0,0],[]);
const stock={maximumItems:10_000_000,maximumCopyBytes:1_000_000_000,maximumCapacityBytes:1_000_000_000,maximumReleaseBytes:1_000_000_000,maximumDepth:256};
const assets=Object.entries(document.assets).map(([id,asset])=>{const decoder=new AssetPixelsJob(asset);while(!decoder.advance(stock).progress.done){}const image=decoder.result();return{id,image:{width:image.width,height:image.height,pixels:image.pixels}};});
const used={copiedItems:0,copiedBytes:0,retainedCapacityBytes:0,releasedBytes:0};
function turn(owner:any,operation:(work:any)=>any){const offer=remainingRetainedGrant(stock,used);offer.maximumItems=Math.min(4096,offer.maximumItems);const work=new RetainedWorkLedger(offer);const result=operation(work);consumeRetainedProgress(stock,used,work.receipt);assert.ok(owner.lastTurnWork()<=4096);return result;}
function close(cursor:any){for(let at=0;at<1_000_000;at++)if(turn(cursor,w=>cursor.advance(4096,w)).done)return;throw Error("retirement did not finish");}
const writer=new SvgWriteJob({assets,nodes},{viewBox:[0,0,...row.size],maxOutputBytes:1<<24,maxWork:1e9});let finished=false;for(let at=0;at<1_000_000;at++)if(turn(writer,w=>writer.advance(4096,w)).done){finished=true;break;}assert.ok(finished);const pages=writer.result();const output=Buffer.concat(Array.from({length:pages.length},(_,at)=>Buffer.from(pages.at(at)))).toString("utf8");const moved=writer.intoRetirement();close(moved.job);if(moved.output)close(moved.output);
const pixels=async(svg:string)=>sharp(Buffer.from(svg)).ensureAlpha().raw().toBuffer();const [expected,actual]=await Promise.all([pixels(row.source),pixels(output)]);assert.equal(expected.length,actual.length);
const sample=(pixels:Buffer,[x,y]:number[])=>Array.from(pixels.subarray((y*row.size[0]+x)*4,(y*row.size[0]+x+1)*4));const samples=Object.fromEntries(Object.entries(row.samples).map(([name,point])=>[name,{source:sample(expected,point as number[]),draw:sample(actual,point as number[])}]));let max=0,changedPixels=0;for(let i=0;i<actual.length;i+=4){let changed=false;for(let channel=0;channel<4;channel++){const diff=Math.abs(actual[i+channel]-expected[i+channel]);max=Math.max(max,diff);changed ||=diff>2;}if(changed)changedPixels++;}
const path=nodes[0].content;assert.equal(path.fill.kind,"pattern");assert.equal(path.stroke.paint.kind,"pattern");assert.equal(path.fill.asset,path.stroke.paint.asset);assert.equal(nodes[0].opacity,row.authored.elementOpacity);assert.deepEqual(nodes[0].groups.map(g=>g.opacity),[row.authored.groupOpacity]);const tileAlpha=Array.from(assets[0].image.pixels).filter((_,at)=>at%4===3);assert.ok(tileAlpha.some(a=>a===255)&&tileAlpha.some(a=>a>0&&a<255));
if(!process.argv.includes("--expect-gap")){assert.equal(path.fill.opacity,row.authored.fillOpacity);assert.equal(path.stroke.paint.opacity,row.authored.strokeOpacity);assert.equal(dropped.style??0,0);assert.ok(max<=2,`pixel channel error ${max}`);}else{assert.equal(path.fill.opacity,undefined);assert.equal(path.stroke.paint.opacity,undefined);assert.equal(dropped.style,2);assert.ok(max>2&&changedPixels>0);assert.ok(samples.fill.draw[3]>samples.fill.source[3]);assert.ok(samples.stroke.draw[3]>samples.stroke.source[3]);}
console.log(JSON.stringify({mode:!process.argv.includes("--expect-gap")?"faithful":"current-gap",fixture:row.authored,tileAlpha,dropped,imported:{elementOpacity:nodes[0].opacity,groupOpacity:nodes[0].groups.map(g=>g.opacity),fill:path.fill,stroke:path.stroke},outputPaintAttributes:output.match(/fill="url[^>]+/)?.[0],comparison:{maxChannelDifference:max,changedPixels,totalPixels:row.size[0]*row.size[1],samples}},null,2));
