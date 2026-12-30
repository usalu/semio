import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { relative, resolve } from "node:path";
import { path, preimage, postimage, source } from "./ifc-edition-session-epoch-shadow.ts";
const h=(bytes:Uint8Array|string)=>createHash("sha256").update(bytes).digest("hex");
if(h(readFileSync(path))!==preimage || h(source)!==postimage)throw Error("epoch plan identity mismatch");
const scripts=["ifc-edition-session-epoch-shadow.ts","ifc-edition-session-epoch.test.ts","ifc-edition-session-epoch-typecheck.ts"].map(name=>({name,sha256:h(readFileSync(resolve(import.meta.dirname,name)))}));
const plan=JSON.stringify({version:1,kind:"edition-session-epoch",owner:relative(process.cwd(),path),preimage,postimage,scripts},null,2)+"\n";
const destination=resolve(import.meta.dirname,"🗑️generated/ifc-epoch-owner-plan.json");await Bun.write(destination,plan);console.log(JSON.stringify({plan:destination,sha256:h(plan),preimage,postimage}));
