import {test,expect} from "bun:test";
import {spawnSync} from "node:child_process";
import {readFileSync} from "node:fs";
import {fileURLToPath} from "node:url";
import {wasmTierOptionsV1} from "./bim-smoke-mode.mjs";
const fixture=JSON.parse(readFileSync(new URL("./bim-wasm-tier-fixture.json",import.meta.url),"utf8"));
test("tier comparison is isolated, pinned, guarded and preserves browser defaults",()=>{
 const oracle=spawnSync("python3",[fileURLToPath(new URL("./bim-wasm-tier-oracle.py",import.meta.url))],{input:JSON.stringify(fixture),encoding:"utf8"});expect(oracle.status,oracle.stderr).toBe(0);const expected=JSON.parse(oracle.stdout);
 for(const c of fixture.cases){const env={BIM_SMOKE_WASM_TIER_UP:c.tier??undefined,BIM_SMOKE_GBXML_GUARD:c.guard??undefined,BIM_SMOKE_COMPONENT_SHA256:c.sha??undefined};const fn=()=>wasmTierOptionsV1({headless:true,args:c.args},env,c.example,c.format,c.viewer);expect(expected[c.id]).toBe(c.result);if(c.result==="refuse")expect(fn,c.id).toThrow();else{const value=fn();expect(value.headless).toBe(true);expect(value.args).toEqual(c.result==="disabled"?[...c.args,"--js-flags=--no-wasm-tier-up"]:c.args);expect(c.args).not.toContain("--js-flags=--no-wasm-tier-up")}}
});
