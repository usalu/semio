import {mock} from "bun:test";
const real=await import("/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📖️status/🟦️.ts");
mock.module("/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📖️status/🟦️.ts",()=>({...real,ownedRequesterEnvironmentV1:(environment:NodeJS.ProcessEnv)=>{(globalThis as any).__calls=((globalThis as any).__calls??0)+1;return {...environment};}}));
