import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFile} from "node:fs/promises";
import rows from "./native-name-splice-preimages.json";
for(const row of rows){const bytes=await readFile(row.path);assert.equal(createHash("sha256").update(bytes).digest("hex"),row.sha256,row.path);assert.equal(bytes.toString().split(row.anchor).length,2,row.path);}
console.log(`${rows.length} exact source preimages and single splice anchors verified`);
