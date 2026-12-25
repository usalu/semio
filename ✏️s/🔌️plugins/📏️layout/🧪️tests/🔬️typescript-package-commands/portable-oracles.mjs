/** 🔮️ Independent library witnesses implement the existing owned portable test interfaces. */
import {createRequire} from "node:module";
import {pathToFileURL} from "node:url";
const require=createRequire(import.meta.url),three=require("three"),lodash=require("lodash");
import {sourcePlanOracle as source} from "../../🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🔀️interchange/🧭️source-plan/🧪️tests/oracles.mjs";
import {createFrameGeometryOracle as frame} from "../../🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🔀️interchange/📐️step/📐️geometry/🧪️tests/oracle.mjs";
import {createBackgroundGeometryOracle as background} from "../../🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🔀️interchange/📐️step/🖍️background/📐️geometry/🧪️tests/oracle.mjs";
import {createDrawingLiftOracle as lift} from "../../🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🔀️interchange/🪆️drawing/🧪️tests/oracles.mjs";
import {createDrawingBirthOracle as birth} from "../../🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🔀️interchange/🪆️drawing/🌱️birth/🧪️tests/oracles.mjs";
import {createTextXmlOracle as xml} from "../../🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🔀️interchange/📦️idml/🔤️text/🧪️tests/oracle.mjs";
import {createPdfPathOracle as pdf} from "../../🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🔀️interchange/📕️pdf/🖍️paths/🧪️tests/oracle.mjs";
import {drawingGraphOracle as graph} from "../../🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🎬️scene/🧵️drawing/🧪️tests/🧵️graph-oracle.mjs";
import {run as plan} from "../../🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/📤️export/🗃️plan/🧪️tests/🔮️oracle.mjs";
import {run as birthSchema} from "../../🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🪆️drawing/🌱️birth/🧪️tests/🔮️oracle.mjs";
import {run as transferSchema} from "../../🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🪆️drawing/🌱️birth/📤️transfer/🧪️tests/🔮️oracle.mjs";
import {plan as drawingPlan} from "../../🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🎬️scene/🧵️drawing/🧪️tests/oracle.mjs";
export const sourcePlanOracle=source;
export const drawingReadOracle={plan:drawingPlan,equal:(a,b)=>lodash.isEqual(a,b)};
/** 🧾️ Materializes export metadata with the platform's own string and buffer operations. */
export const exportMetadataOracle=({kind,name,pageId,documentId,revision})=>{const [extension,mimeType,binary]={json:["json","application/json",false],png:["png","image/png",true],svg:["svg","image/svg+xml",false],pdf:["pdf","application/pdf",true],step:["step","model/step",false],idml:["idml","application/vnd.adobe.indesign-idml-package",true],package:["layout-package.zip","application/zip",true]}[kind],stem=(kind==="package"?name:pageId??name)||"layout";return{pageId,documentId,revisionHex:Buffer.from(revision).toString("hex"),filename:Array.from(stem).slice(0,128).join("").replace(/[^A-Za-z0-9_.-]/gu,"-")+"."+extension,mimeType,encoding:binary?"base64":null};};
/** 🪟️ Selects UTF-8 windows from the code point boundaries of an independent encoder. */
export const boundedEditorOracle={encode:text=>new Uint8Array(Buffer.from(text,"utf8")),spans:(text,stride)=>{const starts=[0];for(const scalar of text)starts.push(starts.at(-1)+Buffer.byteLength(scalar));const at=offset=>starts[lodash.sortedLastIndex(starts,offset)-1],length=starts.at(-1);return lodash.range(Math.floor(Math.max(0,length-1)/stride)+1).map(index=>({start:at(index*stride),end:at(Math.min((index+1)*stride,length))}));},slice:(rows,start,end)=>lodash.slice(rows,start,end),validate:value=>{const Ajv=require("ajv").default,count={type:"integer",minimum:1};return new Ajv({strict:true}).compile({type:"object",required:["textStrideBytes","textMaximumSpanBytes","choicePageRows","cases","choiceTotals"],properties:{textStrideBytes:count,textMaximumSpanBytes:count,choicePageRows:count,choiceTotals:{type:"array",items:count},cases:{type:"array",minItems:1,items:{type:"object",required:["name","unit","repeat"],properties:{name:{type:"string"},unit:{type:"string",minLength:1},repeat:count}}}}})(value);}};
export const frameGeometryOracle=frame(three);
export const backgroundGeometryOracle=background(three);
export const xmlOracle=xml(require("fast-xml-parser"));
export const drawingGraphOracle=graph;
export const equal=(a,b)=>lodash.isEqual(a,b);
export const targetOracle={findIndex:(keys,target)=>lodash.findIndex(keys,key=>key===target)};
export const patchOracle={apply:(before,operations)=>require("fast-json-patch").applyPatch(structuredClone(before),structuredClone(operations),true,false).newDocument};
export const drawingLiftOracle=lift;
export const drawingBirthOracle=birth;
export const runExportPlan=plan;
export const runDrawingBirthSchema=birthSchema;
export const runDrawingTransferSchema=transferSchema;
export async function pdfPathOracle(){
 const canvas=require("@napi-rs/canvas");
 for(const name of ["DOMMatrix","ImageData","Path2D"])if(typeof globalThis[name]==="undefined")globalThis[name]=canvas[name];
 const pdfjs=await import("pdfjs-dist/legacy/build/pdf.mjs");
 pdfjs.GlobalWorkerOptions.workerSrc=pathToFileURL(require.resolve("pdfjs-dist/legacy/build/pdf.worker.mjs")).href;
 return pdf(pdfjs,canvas,three);
}
