import {requirePinnedTestToolV1} from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
const started=Date.now();
try{console.log(JSON.stringify({pinned:requirePinnedTestToolV1("python"),ms:Date.now()-started}));}catch(error){console.log("ERR",String(error).slice(0,600));}
