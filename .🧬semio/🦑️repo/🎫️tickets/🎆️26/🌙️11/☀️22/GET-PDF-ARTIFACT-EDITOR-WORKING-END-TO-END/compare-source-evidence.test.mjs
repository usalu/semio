import {test} from "node:test";
import assert from "node:assert/strict";
import {validateSource} from "./compare-source-evidence.mjs";
const h=n=>String(n).repeat(64),readers=["pymupdf","pypdf"];
const report=lang=>({step:lang+": Compare revision fence",pass:true,evidence:{phase:"complete",error:"",selectedBefore:true,selectedAfter:true,rowsWhileStale:0,staleText:lang==="en"?"The document changed. Run Compare again.":"Das Dokument wurde geändert. Vergleichen Sie erneut.",fixture:{pages:2,beforeSha256:h(1),afterSha256:h(2),readers},saved:{pages:2,sha256:h(3),readers}}});
const log=lang=>({step:lang+" compare source: no console errors beyond known noise",pass:true,evidence:{faults:[],intended:[]}});
const good=[report("en"),log("en"),report("de"),log("de")];
test("requires both selected rows, stale message, no stale actions, two readers and clean console",()=>{assert.equal(validateSource(good),true);for(const mutate of [v=>v.reverse(),v=>v[0].evidence.selectedBefore=false,v=>v[0].evidence.selectedAfter=false,v=>v[0].evidence.rowsWhileStale=1,v=>v[2].evidence.staleText="",v=>v[0].evidence.saved.sha256=v[0].evidence.fixture.afterSha256,v=>v[2].evidence.fixture.pages=1,v=>v[3].evidence.faults.push("error")]){const v=structuredClone(good);mutate(v);assert.equal(validateSource(v),false)}});

import {mkdtemp,mkdir,readFile,writeFile,rm,symlink} from "node:fs/promises";
import {fileURLToPath} from "node:url";
import {join} from "node:path";
import {createHash} from "node:crypto";
import {readSourceEvidence,publishSourceTerminal} from "./compare-source-evidence.mjs";
const gen=fileURLToPath(new URL("./🗑️generated/",import.meta.url));
const digest=b=>createHash("sha256").update(b).digest("hex");
test("requires physical locale artifacts and an unchanged sealed candidate",async()=>{const root=await mkdtemp(join(gen,"source-evidence-"));try{const browser=join(root,"browser");await mkdir(browser);const vals=structuredClone(good);for(const [i,lang] of ["en","de"].entries()){const dir=join(browser,"compare-source-"+lang);await mkdir(dir);for(const [file,field] of [["before.pdf","beforeSha256"],["after.pdf","afterSha256"]]){const data=await readFile(join(gen,"compare-source-fixture",file));await writeFile(join(dir,file),data);vals[i*2].evidence.fixture[field]=digest(data)}const data=await readFile(join(gen,"compare-source-fixture","edited-control.pdf"));await writeFile(join(browser,lang+"-compare-source-edited.pdf"),data);vals[i*2].evidence.saved.sha256=digest(data)}await writeFile(join(browser,"journey.json"),JSON.stringify(vals));assert.equal((await readSourceEvidence(root)).pass,true);const path=join(browser,"compare-source-de","before.pdf");await rm(path);await symlink(join(browser,"compare-source-en","before.pdf"),path);assert.equal((await readSourceEvidence(root)).pass,false);await rm(path);await writeFile(path,await readFile(join(gen,"compare-source-fixture","before.pdf")));const identity={sha256:h(1),captureSha256:h(2)};const out=await publishSourceTerminal({output:root,site:"/candidate",code:0,expected:identity,verify:async()=>identity});assert.equal(out.pass,true);await assert.rejects(publishSourceTerminal({output:root,site:"/candidate",code:0,expected:identity,verify:async()=>identity}),{code:"EEXIST"})}finally{await rm(root,{recursive:true,force:true})}});
