/** 🗄️ Law: the declared retention of the change journal outlives a mass rewrite of the live tree, so the cursor of a warm land overlay survives it and the overlay is refreshed from the log instead of walking the whole tree again (a 53,000 file rewrite at 230 bytes a row filled 12 of the 16 segments the log kept before).
 * @see ../../🧬️schema/🔣️.json Policy segmentsKept and segmentBytes */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import {CHANGE_JOURNAL_POLICY_V1 as policy} from "../../🟦️.ts";

const here=dirname(fileURLToPath(import.meta.url)),schema=join(here,"..","..","🧬️schema","🔣️.json");
const python=(()=>{try{return spawnSync("python3",["-I","-c","print(1)"]).status===0?"python3":"python";}catch{return"python";}})();

test("the log reaches back past five times a mass rewrite plus an hour of traffic and one answer can carry them",()=>{
 const rowBytes=230,mass=53000,traffic=1000*60,kept=policy.segmentsKept*policy.segmentBytes;
 expect(kept/rowBytes).toBeGreaterThan(5*(mass+traffic));
 expect(policy.maximumRowsPerAnswer).toBeGreaterThanOrEqual(mass+traffic);
});

test("an independent Python reading of the schema file declares the same retained bytes",()=>{
 const read=spawnSync(python,["-I","-c","import json,sys;p=json.load(open(sys.argv[1]))['definitions']['Policy']['const'];print(p['segmentsKept']*p['segmentBytes'])",schema],{encoding:"utf8"});
 expect(Number(read.stdout.trim())).toBe(policy.segmentsKept*policy.segmentBytes);
});
