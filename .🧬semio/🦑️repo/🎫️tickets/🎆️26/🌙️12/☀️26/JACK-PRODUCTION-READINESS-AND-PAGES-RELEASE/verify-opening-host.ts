import {readFile} from "node:fs/promises";
import {createHash} from "node:crypto";
import {join,resolve} from "node:path";
import assert from "node:assert/strict";
import {openingHostRetirementV1} from "./opening-host-retirement-transform";
const root=resolve("."),dir=join(import.meta.dirname,"🗑️generated/hostretire"),manifest=JSON.parse(await readFile(join(dir,"manifest.json"),"utf8")),hash=(x:Uint8Array|string)=>createHash("sha256").update(x).digest("hex");
assert.equal(hash(await readFile(join(dir,manifest.patch))),manifest.patchSha256);for(const row of manifest.files){const before=await readFile(join(root,row.path),"utf8");assert.equal(hash(before),row.pre);const after=openingHostRetirementV1(row.path,before);assert.equal(hash(after),row.post);new Bun.Transpiler({loader:"ts"}).transformSync(after);console.log(row.path,"verified")};
