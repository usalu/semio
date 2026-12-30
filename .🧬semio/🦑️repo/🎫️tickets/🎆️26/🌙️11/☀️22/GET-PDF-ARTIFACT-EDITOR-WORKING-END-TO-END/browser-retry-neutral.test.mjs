import {test} from "node:test";
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {passed} from "./reconcile-pages-acceptance.mjs";
const cases=JSON.parse(readFileSync(new URL("./browser-retry-neutral.json",import.meta.url),"utf8"));
const exact={sha256:"a".repeat(64),captureSha256:"b".repeat(64)},hash="c".repeat(64);
for(const c of cases)test(c.name,()=>{const expected=["boot","save"],rows=c.rows;const candidate=rows.length===expected.length&&expected.every(g=>rows.filter(r=>r.group===g).length===1)&&rows.every(r=>/^[a-z][a-z0-9-]*$/.test(r.source)&&passed("candidate",[r.group+"-job"],{site:"candidate",interrupted:false,siteIdentity:{sha256:r.site==="s"?exact.sha256:"d".repeat(64),captureSha256:r.capture==="c"?exact.captureSha256:"d".repeat(64)},results:[{name:r.job,exitCode:r.exit,evidenceSha256:hash}]},exact,[{name:r.job,pass:r.evidence,sha256:r.hash?hash:"d".repeat(64)}]));assert.equal(candidate,c.pass)});
