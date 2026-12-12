/** 🎯️ A Cargo selection is priced at no more than the peak its own class measured (vector shared with the Rust twin and the Python oracle).
 * @see ./🐍️oracle/selection-peak.py */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {fileURLToPath} from "node:url";
import {cargoSelectionPeakHintV1} from "../../🦀️cargo-grant/🟦️.ts";
import {requirePinnedTestToolV1} from "../../../../🧪️testing/🧰️toolchain/🟦️.ts";
import fixture from "./🧫️fixtures/selection-peak.json";

test("a measured selection class caps the closure hint, an unmeasured one keeps it",()=>{
 for(const row of fixture.cases as readonly {name:string;hint?:number;measured?:number;expected?:number}[])expect(cargoSelectionPeakHintV1(row.hint,row.measured),row.name).toBe(row.expected);
});

test("the python oracle agrees",()=>{
 const result=spawnSync(requirePinnedTestToolV1("python"),["-I",fileURLToPath(new URL("./🐍️oracle/selection-peak.py",import.meta.url)),fileURLToPath(new URL("./🧫️fixtures/selection-peak.json",import.meta.url))],{encoding:"utf8"});
 expect(result.status,result.stderr).toBe(0);
});
