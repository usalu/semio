import {spawnSync} from "node:child_process";
import {readFileSync,writeFileSync} from "node:fs";
import {join} from "node:path";

const root=import.meta.dir,fixture=join(root,"🗑️generated/receipt-fixture"),result=spawnSync("python3",[join(root,"verify-play-receipt.py"),fixture,join(fixture,"receipt.json")],{encoding:"utf8"});
if(result.status!==0||result.stdout.trim()!=="9c92ce97cbb7943d7b02899d75c41f7ea87079f98c1229b9117c46d1e1937e5b")throw Error(result.stderr||"Cohort digest differs");
const marker=join(fixture,".cache/b/p/m/play/release/pages/play/.semio-artifact.json"),before=readFileSync(marker);
try{writeFileSync(marker,"tampered");const bad=spawnSync("python3",[join(root,"verify-play-receipt.py"),fixture,join(fixture,"receipt.json")],{encoding:"utf8"});if(bad.status===0||!bad.stderr.includes("Receipt mismatch: play"))throw Error("Tampered artifact was accepted");}finally{writeFileSync(marker,before);}
console.log("Independent Node fixture and Python receipt verifier agree");
