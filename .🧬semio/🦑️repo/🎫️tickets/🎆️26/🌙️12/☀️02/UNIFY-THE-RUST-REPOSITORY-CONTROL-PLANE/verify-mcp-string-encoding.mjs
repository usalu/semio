import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
const vectors=JSON.parse(readFileSync(process.argv[2],"utf8"));
for (const {text,wire} of vectors) {
 const encoded=JSON.stringify(text).replace(/[<>&\u2028\u2029]/gu,c=>"\\u"+c.charCodeAt(0).toString(16).padStart(4,"0"));
 assert.equal(encoded,wire);
}
console.log(JSON.stringify({cases:vectors.length,verified:true}));
