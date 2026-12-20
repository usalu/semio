import {createFleetRegistryV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts";
const registry=createFleetRegistryV1({storeRoot:"/Users/Shared/semio-store",group:"g1",ttlMilliseconds:0,timeoutMilliseconds:60000,pinsPath:"/tmp/multicore-pins.json"});
const times:number[]=[];
for(let i=0;i<12;i++){const t=performance.now();await registry.refresh(true);times.push(Math.round(performance.now()-t));await new Promise(r=>setTimeout(r,500));}
console.log("refresh ms",times.join(" "),"origins",Object.keys(registry.origins()).length);
