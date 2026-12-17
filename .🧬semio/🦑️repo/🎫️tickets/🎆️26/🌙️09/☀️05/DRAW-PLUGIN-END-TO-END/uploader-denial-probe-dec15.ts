import {remoteCacheFetchV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🛰️fleet/🟦️.ts";
const root=process.cwd(),f=remoteCacheFetchV1({SEMIO_UNIT_CACHE_WORKSPACE_ROOT:root},{root});
const z="0".repeat(64),u="http://192.168.178.70:6094/main";
for(const [m,p] of [["GET","/ac/"+z],["HEAD","/ac/"+z],["HEAD","/cas/"+z],["PUT","/cas/"+z]]){const r=await f(u+p,{method:m,body:m==="PUT"?new Uint8Array(0):undefined});console.log(m,p.slice(0,5),r.status,(await r.text()).slice(0,200));}
