import {compileUnitsForHostV1} from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🏗️build/🎟️capacity/🧮️units/🟦️.ts";
const r=await compileUnitsForHostV1({environment:{}});
console.log(JSON.stringify({host:r.host,decision:r.decision}));
