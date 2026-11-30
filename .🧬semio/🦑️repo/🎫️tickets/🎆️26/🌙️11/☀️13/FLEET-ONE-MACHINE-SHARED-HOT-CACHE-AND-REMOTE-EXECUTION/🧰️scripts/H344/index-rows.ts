import {readFileSync} from "node:fs";
import {unpackFactIndexV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🕰️generations/🟨️.mjs";
const i=unpackFactIndexV1(readFileSync("/Users/ueli/Documents/semio/.cache/b/g/m/generations/x/74dd47601a9bea82252618f7309ea7dc00b4e32372581c8d51c716a9c3e8243e.facts.br"),2**31);
console.log(Object.keys(i.owners).length,Array.isArray(i.rows)?i.rows.length:Object.keys(i.rows).length, JSON.stringify(i.rows[0]).slice(0,200), Object.keys(i.classes??{}).length);
