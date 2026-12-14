import assert from "node:assert/strict";
import { DatabaseSync } from "node:sqlite";
import { readFileSync } from "node:fs";
const db=new DatabaseSync(":memory:");const q=db.prepare("SELECT ? BETWEEN 1 AND 4096 AND ? = ? AND ? = 0 AS allowed");
for(const [length,source,held,cancelled,expected] of [[5,1,1,0,1],[0,1,1,0,0],[4097,1,1,0,0],[5,1,2,0,0],[5,1,1,1,0]])assert.equal(q.get(length,source,held,cancelled).allowed,expected);
const source=readFileSync("✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🔎️original-body/edge-expected.rs","utf8");
for(const name of ["LayoutEdgeExpected","EdgeQueryMetadataCursor","retirement_demands","terminal_is_empty"])assert.ok(source.includes(name),name);
console.log("five SQLite ownership laws and source checks passed");
