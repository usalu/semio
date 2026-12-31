import {plugin} from "bun";import {existsSync,readFileSync} from "node:fs";
const L="/Users/ueli/Documents/semio/",T=process.env.STAGE_TREE!+"/";
plugin({name:"overlay",setup(b){b.onLoad({filter:/decision\/[^\/]*\.ts$/},a=>{const p=a.path.startsWith(L)?T+a.path.slice(L.length):a.path,f=process.env.STAGE_ON==="1"&&existsSync(p)?p:a.path;return {contents:readFileSync(f,"utf8"),loader:f.endsWith("json")?"json":"ts"};});}});
