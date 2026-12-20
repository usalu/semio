/** 📌️ Contract: the Node.js version of every bootstrap asset equals `engines.node` of the root package.json, so setup never fails with "The Node.js pin differs from package.json engines.node" and every platform has an asset.
 * @see ./🐍️.py
 * @see ../../🧬️schema/🔣️.json */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {readFileSync} from "node:fs";
import {join} from "node:path";

const here=import.meta.dir,bootstrap=join(here,"../.."),root=join(bootstrap,"../../../../../..");
const pins=join(bootstrap,"🧬️schema/🔣️.json"),manifest=join(root,"package.json");

test("every Node.js pin of the bootstrap equals engines.node of the root package, equal to the Python model",()=>{
 const oracle=spawnSync("python3",["-I",join(here,"🐍️.py"),manifest,pins],{encoding:"utf8"});
 expect(oracle.status,oracle.stderr).toBe(0);
 const model=JSON.parse(oracle.stdout) as {engines:string;pins:string[];platforms:string[]};
 const engines=JSON.parse(readFileSync(manifest,"utf8")).engines.node as string;
 expect(model.engines).toBe(engines);
 expect(model.pins,"one pinned version, the engines version").toEqual([engines]);
 expect(model.platforms).toEqual(["darwin-arm64","darwin-x64","linux-arm64","linux-x64","win32-arm64","win32-x64"]);
 const assets=(JSON.parse(readFileSync(pins,"utf8")).definitions.Pins.const.assets as {tool:string;version:string;url:string}[]).filter(row=>row.tool==="node");
 for(const row of assets)expect(row.url,`${row.version} in its url`).toContain(`v${engines}/`);
});
