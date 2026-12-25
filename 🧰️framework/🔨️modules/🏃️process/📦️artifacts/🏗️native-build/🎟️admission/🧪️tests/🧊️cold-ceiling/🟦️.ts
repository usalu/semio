/** 🧊️ Contract: the cold source-size forecast of a never measured metadata unit never exceeds what its class has ever needed, with margin. Vectors are shared with the Rust broker and derived by an independent Python oracle.
 * @see ./🔣️.json
 * @see ./🐍️.py */
import {expect,test} from "bun:test";
import {fileURLToPath} from "node:url";
import {requireTestToolV1} from "../../../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {classCeilingBytesV1,predictPeakBytesV1} from "../../🟦️.ts";
import fixture from "./🔣️.json";

test("the forecasts of the broker equal the oracle's",()=>{
 const done=Bun.spawnSync([requireTestToolV1("python"),"-I",fileURLToPath(new URL("./🐍️.py",import.meta.url))]);
 expect(done.exitCode).toBe(0);
 expect(JSON.parse(new TextDecoder().decode(done.stdout))).toEqual(fixture.cases.map(row=>row.bytes));
 expect(fixture.cases.map(row=>classCeilingBytesV1(row.key,predictPeakBytesV1([],{kloc:row.kloc,component:null}),new Map(row.rows.map(peak=>[peak.key,[{peakRssBytes:peak.peakMegabytes*1048576}]]))))).toEqual(fixture.cases.map(row=>row.bytes));
});
