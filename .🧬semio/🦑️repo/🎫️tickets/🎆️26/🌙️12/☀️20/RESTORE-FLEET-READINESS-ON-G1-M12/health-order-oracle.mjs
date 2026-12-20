import {readFileSync} from "node:fs";
import assert from "node:assert/strict";
import Ajv from "ajv";

const base="🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/";
const fixture=JSON.parse(readFileSync(base+"🔁️replica/🔒️lock/🧪️tests/💓️health-order.json","utf8"));
const definitions=JSON.parse(readFileSync(base+"🛡️resilience/🧬️schema/🔣️.json","utf8")).definitions;
const validate=new Ajv({strict:false}).compile({$ref:"#/definitions/Health",definitions});
const initial={version:1,wallMs:fixture.initialWallMs,pid:fixture.pid,code:"a".repeat(64),store:"ok",storeSinceMs:0,pending:null,failures:[],trust:{scope:"shared-source",verifiedMs:null,lostMs:null,lostKind:null}};
const main={...initial,wallMs:fixture.changedWallMs,trust:{...initial.trust,verifiedMs:fixture.verifiedMs}};
const pulse={...main,wallMs:fixture.heartbeatWallMs,sweep:{state:"verifying",phase:fixture.phase,sinceMs:main.wallMs}};
const lateMain={...main,wallMs:Math.max(main.wallMs,pulse.wallMs)};
for(const value of [initial,main,pulse,lateMain])assert.equal(validate(value),true,JSON.stringify(validate.errors));
assert.equal(lateMain.trust.verifiedMs,fixture.verifiedMs);assert.equal(lateMain.wallMs,fixture.heartbeatWallMs);
assert.equal(pulse.trust.verifiedMs,fixture.verifiedMs);assert.equal(pulse.sweep.state,fixture.expectedSweep);
console.log("health ordering fixture agrees with Ajv schema");
