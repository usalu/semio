import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFile} from "node:fs/promises";
import {createRequire} from "node:module";
import {resolve} from "node:path";
import plan from "./native-name-bounded-owner-test-plan.json";
const sha=(s:string)=>createHash("sha256").update(s).digest("hex"),diff:typeof import("diff")=createRequire(import.meta.url)("diff");
const patch=await readFile(new URL("./native-name-bounded-owner-test.patch",import.meta.url),"utf8");assert.equal(sha(patch),plan.patch);const parts=diff.parsePatch(patch);assert.equal(parts.length,1);const part=parts[0]!;assert.equal(part.oldFileName,"a/"+plan.file);assert.equal(part.newFileName,"b/"+plan.file);
const before=await readFile(resolve(plan.file),"utf8");assert.equal(sha(before),plan.from);const after=diff.applyPatch(before,part);assert.equal(typeof after,"string");assert.equal(sha(after as string),plan.to);console.log(JSON.stringify({checked:1,writes:0,patch:plan.patch}));
