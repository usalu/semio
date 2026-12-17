import assert from "node:assert/strict";
import {hostInstallTopV1,orderHostWaitersV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts";
const older={arrivedAtMs:1797114585406,pid:60856,request:{id:"worksheet",priority:"batch"}};
const newer={arrivedAtMs:1797115026506,pid:68610,request:{id:"installer",priority:"interactive",install:true}};
const order=rows=>orderHostWaitersV1(hostInstallTopV1(rows)).map(row=>row.request.id);
assert.deepEqual(order([older,newer]),["installer","worksheet"]);
assert.deepEqual(order([{...older,request:{...older.request,priority:"top"}},newer]),["worksheet","installer"]);
assert.deepEqual(order([older,{...newer,request:{...newer.request,install:false}}]),["installer","worksheet"]);
console.log("Shared decision promotion and older top ordering passed");
