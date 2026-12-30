import { Database } from "bun:sqlite";
const path="✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧱️din4108/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎯️evaluation-work/🧪️tests/case.json";
const rows=(await Bun.file(path).json()).contractSizing;
const db=new Database(":memory:");
const query=db.query("WITH RECURSIVE n(v) AS (SELECT 1 UNION ALL SELECT v*2 FROM n WHERE v < ? + 2 * (? + 2 * max(?, ?, ?))) SELECT max(v) AS work FROM n");
for(const r of rows){const actual=query.get(r.base,r.headroom,...r.placements).work;if(actual!==r.expected)throw Error(JSON.stringify({r,actual}));}
console.log(JSON.stringify({vectors:rows.length,expected:rows.map(r=>r.expected)}));
