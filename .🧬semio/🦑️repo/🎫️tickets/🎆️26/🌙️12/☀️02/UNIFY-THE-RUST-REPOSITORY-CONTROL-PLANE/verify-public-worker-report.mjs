/** 🧪 Verifies current fleet help and the authenticated public worker report on one frozen CLI. */
import assert from "node:assert/strict";
import {spawnSync} from "node:child_process";
import {resolve} from "node:path";

const [binary,root=process.cwd(),mode] = process.argv.slice(2);
assert(binary && (mode===undefined || mode==="help"),"Pass the frozen public repo executable and optionally a checkout and help mode");
const env={...process.env,SEMIO_REPO_PROFILE:"1"};
const run=(args,timeout=5000)=>spawnSync(resolve(binary),args,{cwd:resolve(root),env,encoding:"utf8",timeout});
for (const language of ["en","de"]) {
    const help=run(["--lang="+language,"fleet","status","--help"]);
    assert.equal(help.status,0,help.stderr+String(help.error??""));
    assert.match(help.stdout,/rates, broken, health, findings, sources/);
    if (mode==="help") continue;
    const workers=run(["--lang="+language,"fleet","status","--section=workers","--json"],25000);
    assert.equal(workers.status,0,workers.stderr+String(workers.error??""));
    assert.match(workers.stderr,/\ttool\.fleet\.workers\.native-report\t/);
    const report=JSON.parse(workers.stdout);
    assert.equal(report.version,1);
    assert(Object.keys(report.sections).every(section=>section==="workers"));
    if(report.sections.workers)assert(Array.isArray(report.sections.workers.rows));
}
console.log(mode==="help"?"Current fleet help passed English and German.":"Public native fleet worker report and help passed English and German.");
