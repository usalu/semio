import {createHash} from "node:crypto";import {mkdir,readFile,writeFile} from "node:fs/promises";import {join} from "node:path";
const g=join(import.meta.dir,"🗑️generated"),stage="stdio-ifc4-utf8-path-and-driver-budget-delta";
const old="62553ed3b51e890e49c5324faf4fb491732ccabf3c63ef63aa66c4d7f398ac99",live="ef255bc75f978a79e50d182e7ec610ab724582233e191a343816aec4def00a96";
const path="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/4️⃣4/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🦀️.rs";
const hash=x=>createHash("sha256").update(x).digest("hex");if(hash(await readFile(path))!==live)throw Error("live preimage changed");
let s=await readFile(join(g,"stdio-ifc4-typed-wrapper-fixture-delta","objects",old),"utf8");if(hash(s)!==old)throw Error("old object changed");
function rep(a,b){if(s.split(a).length!==2)throw Error("anchor");s=s.replace(a,b)}
rep("    /// ⏱️ Reserves once, then copies at most sixty source bytes per paid turn.", "    /// ⏱️ Reserves once, then copies at most 42 source bytes per paid turn.");
rep("        if !cx.charge_work_units(64) { return Ok(false); }\n        let fixed", "        if !cx.charge_work_units(46) { return Ok(false); }\n        let fixed");
rep("grant.maximum_copy_bytes.min(fixed + 60)", "grant.maximum_copy_bytes.min(fixed + 42)");
const next=hash(s),d=join(g,stage);await mkdir(join(d,"objects"),{recursive:true});await writeFile(join(d,"objects",next),s);const u=JSON.stringify([[path,live,old,next]]);await writeFile(join(d,"updates.json"),u);console.log(JSON.stringify({stage,object:next,manifest:hash(u),live,old}));
