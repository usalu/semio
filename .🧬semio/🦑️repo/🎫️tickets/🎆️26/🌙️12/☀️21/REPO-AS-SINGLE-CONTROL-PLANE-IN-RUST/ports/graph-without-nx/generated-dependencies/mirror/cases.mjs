import { readFileSync } from "node:fs";
import { scan } from "./mirror.mjs";
const set = l => JSON.stringify([...new Set(l)].sort());
let n = 0; for (const c of JSON.parse(readFileSync(process.argv[2], "utf8")).cases) for (const [k, t] of [["run", false], ["all", true]]) if (set(c[k]) !== set(scan(c.source, t))) { n++; console.log(c.name, k, set(c[k]), set(scan(c.source, t))); }
console.log("mirror differences", n);
