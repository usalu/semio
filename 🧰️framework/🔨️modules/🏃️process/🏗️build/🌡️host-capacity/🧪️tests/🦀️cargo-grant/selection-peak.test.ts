/** 🎯️ Only a subcommand that compiles no unit is priced at the peak its run measured (vector shared with the Rust twin and the Python oracle).
 * @see ./🐍️oracle/selection-peak.py */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {fileURLToPath} from "node:url";
import {cargoUnitlessPeakV1} from "../../🦀️cargo-grant/🟦️.ts";
import {requirePinnedTestToolV1} from "../../../../🧪️testing/🧰️toolchain/🟦️.ts";
import fixture from "./🧫️fixtures/selection-peak.json";

test("only a subcommand that compiles no unit keeps its measured run peak",()=>{
 for(const row of fixture.cases as readonly {name:string;measured?:number;subcommand?:string;expected?:number}[])expect(cargoUnitlessPeakV1(row.measured,row.subcommand),row.name).toBe(row.expected);
});

test("the python oracle agrees",()=>{
 const result=spawnSync(requirePinnedTestToolV1("python"),["-I",fileURLToPath(new URL("./🐍️oracle/selection-peak.py",import.meta.url)),fileURLToPath(new URL("./🧫️fixtures/selection-peak.json",import.meta.url))],{encoding:"utf8"});
 expect(result.status,result.stderr).toBe(0);
});
