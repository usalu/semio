/** 🏷️ Contract: the browser target carries hashed symbol names, so the name section of the Puzzle core stays near 20 MB instead of 194 MB and wasm-bindgen does not parse them all.
 * @see ../../../../../../../../../.cargo/config.toml (`[target.wasm32-unknown-unknown]`) */
import {test,expect} from "bun:test";
import {spawnSync} from "node:child_process";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import {runtimeParseTomlV1} from "../../../../../../../../📦️packages/🟦️typescript/⚙️runtime/📄️parse/🟦️.ts";
import {requireTestToolV1} from "../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import fixture from "./hashed-names.json" with {type:"json"};

const root=resolve(import.meta.dir,"../../../../../../../../..");
test("the browser target compiles with hashed symbol names, as the TOML parser and Python tomllib both read it",()=>{
 const config=runtimeParseTomlV1(readFileSync(resolve(root,fixture.config),"utf8")) as {target:Record<string,{rustflags:string[]}>},flags=config.target[fixture.target].rustflags;
 for(const pair of fixture.flags)expect(flags.join(" ")).toContain(pair.join(" "));
 const python=spawnSync(requireTestToolV1("python"),["-I","-c","import json,sys,tomllib;print(json.dumps(tomllib.load(open(sys.argv[1],'rb'))['target'][sys.argv[2]]['rustflags']))",resolve(root,fixture.config),fixture.target],{encoding:"utf8"});
 expect(python.status,python.stderr).toBe(0);
 expect(JSON.parse(python.stdout)).toEqual(flags);
});
