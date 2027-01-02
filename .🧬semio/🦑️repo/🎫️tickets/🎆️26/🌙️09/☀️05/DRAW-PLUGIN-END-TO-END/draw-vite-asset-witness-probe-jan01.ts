import {mkdtemp,writeFile,readFile,rm} from "node:fs/promises";
import {join,resolve,relative} from "node:path";
import {build} from "vite";
import assert from "node:assert/strict";
import {drawSourceWitnessPluginsV2,GLTF_VITE_WITNESS_OWNER} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🔌️vite-plugins/🧾️draw-source-witness/🟦️.ts";
const root=await mkdtemp(resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END/🗑️generated/vite-asset-"));
const seen:Record<string,string[]>={load:[],transform:[],watch:[]};
try {
 await Promise.all(Object.entries({"index.html":'<script type="module" src="/entry.ts"></script>',"entry.ts":'import icon from "./icon.svg?url"; import direct from "./direct.svg"; import font from "./font.woff2?url"; import "./style.css"; console.log(icon,direct,font);',"style.css":'body { background:url("./background.svg") }',"icon.svg":"<svg></svg>","direct.svg":"<svg><path/></svg>","background.svg":"<svg><rect/></svg>","font.woff2":"synthetic-font"}).map(([name,value])=>writeFile(join(root,name),value)));
 const source=drawSourceWitnessPluginsV2(root,["entry.ts"],GLTF_VITE_WITNESS_OWNER);
 const id=(value:string)=>relative(root,value.split("?")[0]!)+(value.includes("?")?"?"+value.split("?")[1]:"");
 await build({root,configFile:false,logLevel:"silent",plugins:[{name:"observe-asset-hooks",enforce:"pre",load(value){if(value.startsWith(root))seen.load.push(id(value));},transform(_code,value){if(value.startsWith(root))seen.transform.push(id(value));},buildEnd(){seen.watch=this.getWatchFiles().filter(x=>x.startsWith(root)).map(id);}},source.main as never],build:{outDir:"out",minify:false,assetsInlineLimit:0}});
 const witness=JSON.parse(await readFile(join(root,"out/.semio-vite-sources.json"),"utf8"));
 const inputs=witness.inputs.map((row:{path:string})=>row.path);
 for(const name of ["icon.svg","direct.svg","font.woff2","background.svg"])assert(inputs.includes(name),"missing asset input: "+name);
 console.log(JSON.stringify({seen,inputs,outputs:witness.outputs.map((row:{path:string})=>row.path)}));
} finally { await rm(root,{recursive:true,force:true}); }
