import assert from "node:assert/strict";
import { localSiteComponentSelectionV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🎮️playground/🧭️session/🌐️static-site/🏗️producer/🟦️.ts";

const sourceCut = process.argv[2];
assert.ok(sourceCut);
const variant = "bitmap";
const held = localSiteComponentSelectionV1(sourceCut, variant);
const live = localSiteComponentSelectionV1(process.cwd(), variant);
assert.deepEqual(live.declared, held.declared);
assert.ok(held.declared.includes("wfc"));
assert.equal(held.playground.variant, variant);
console.log(JSON.stringify({ variant, declared: held.declared }));
