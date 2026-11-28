import { rewriteParameterProperties } from "./erasable-fix.ts";
import { readFileSync } from "node:fs";
const f = process.argv[2]; const r = rewriteParameterProperties(f, readFileSync(f, "utf8")); console.log(r.out); console.error(r.issues);
