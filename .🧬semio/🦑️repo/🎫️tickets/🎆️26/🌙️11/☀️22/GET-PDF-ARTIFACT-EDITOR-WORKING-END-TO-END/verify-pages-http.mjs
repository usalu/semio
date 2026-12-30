/** 🌐️ Verifies every projected PDF Pages asset over a checkout's loopback preview. */
import fs from "node:fs/promises";import {createHash} from "node:crypto";import p from "node:path";const [checkout,base]=process.argv.slice(2);
const url=new URL(base);if(url.protocol!=="http:"||url.hostname!=="127.0.0.1"||!url.port||url.pathname!=="/"||url.search||url.hash||url.username||url.password)throw Error("Expected loopback deployment preview");
const recorded=JSON.parse(await fs.readFile(p.join(checkout,".semio-pdf-pages.json"),"utf8"));
const inventory=recorded && typeof recorded==="object" && !Array.isArray(recorded) ? Object.fromEntries(Object.entries(recorded).map(([asset, digest]) => [asset, String(digest).replace(/^retained:/u, "")])) : undefined;
if (!inventory || typeof inventory!=="object" || Array.isArray(inventory) || !inventory["index.html"] ||
    Object.entries(inventory).some(([asset,sha])=>!asset || asset.split("/").some(part=>!part||part==="."||part===".."||part.includes(String.fromCharCode(92))||part.includes(String.fromCharCode(0))) ||
      typeof sha!=="string" || !/^[0-9a-f]{64}$/u.test(sha))) throw Error("Invalid projected asset inventory");
const paths=Object.keys(inventory).map(asset=>({asset,route:asset.split("/").map(encodeURIComponent).join("/")}));
paths.push({asset:"index.html",route:""});
const rows=[];
for(let offset=0;offset<paths.length;offset+=6) await Promise.all(paths.slice(offset,offset+6).map(async({asset,route})=>{
  const expected=(await fs.stat(p.join(checkout,asset))).size;
  const response=await fetch(new URL(route,url),{method:"GET",redirect:"manual",signal:AbortSignal.timeout(15000)});
  const length=response.headers.get("content-length"),mime=response.headers.get("content-type");
  const hash=createHash("sha256");let transferred=0;for await(const chunk of response.body??[]){hash.update(chunk);transferred+=chunk.length;}
  rows.push({asset,route,status:response.status,expected,actual:length===null?null:Number(length),mime,transferred,bytesMatch:transferred===expected&&hash.digest("hex")===inventory[asset]});
}));
const typesByExtension = new Map([
  [".html","text/html"], [".js","text/javascript"], [".mjs","text/javascript"],
  [".css","text/css"], [".json","application/json"], [".wasm","application/wasm"],
  [".bin","application/octet-stream"], [".svg","image/svg+xml"], [".ico","image/x-icon"],
  [".png","image/png"], [".otf","font/otf"], [".ttf","font/ttf"], [".woff","font/woff"], [".woff2","font/woff2"],
]);
const collisions=new Set(rows.map(r=>r.route)).size!==rows.length;
const bad=rows.filter(r=>{
  const expectedType=typesByExtension.get(p.extname(r.asset));
  return r.status!==200||r.actual!==r.expected||!r.mime||!r.bytesMatch||
    (expectedType!==undefined&&r.mime.split(";",1)[0]!==expectedType);
});
const types=Object.fromEntries([...new Set(rows.map(r=>r.mime))].sort().map(mime=>[mime,rows.filter(r=>r.mime===mime).length]));
const sum=rows.filter(r=>r.route).reduce((n,r)=>n+r.actual,0);
console.log(JSON.stringify({pass:!collisions&&bad.length===0,routes:rows.length,projectedAssets:rows.length-1,bytes:sum,duplicateEncodedPaths:collisions,types,bad},null,2));
if(collisions||bad.length)process.exitCode=1;