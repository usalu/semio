import {readBudgetPackagesV1,cargoBudgetV1,sourcePathOffendersV1} from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📏️path-envelope/📐️budget/🟦️.ts";
import {spawnSync} from "node:child_process";
const w="/Users/ueli/Documents/semio";let t=performance.now();const lap=(n:string)=>{const x=performance.now();console.log(n,Math.round(x-t));t=x;};
const files=spawnSync("git",["ls-files","-z","--cached"],{cwd:w,maxBuffer:1<<30}).stdout.toString().split("\0").filter(Boolean);lap("files "+files.length);
const packages=readBudgetPackagesV1(w,files);lap("packages "+packages.length);
const r=cargoBudgetV1(packages);lap("budget");
require("fs").writeFileSync("/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️17/SELF-IMPROVING-WORK-FLEET-WITH-WORKER-BLOCKER-REPORTS/🗑️generated/offenders.json",JSON.stringify(r.offenders.map(o=>[o.length,o.root,o.target,o.profile,o.subject])));
const s=sourcePathOffendersV1(files);lap("source "+s.length);
