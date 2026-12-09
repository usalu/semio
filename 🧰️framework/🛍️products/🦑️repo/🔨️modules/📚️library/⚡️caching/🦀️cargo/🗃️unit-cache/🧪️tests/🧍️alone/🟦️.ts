/** 🧍️ Contract: the unit cache tells the scheduler wrapper (`SEMIO_RUSTC_UNIT_ALONE`, the `alone` field of `AdmitRequestV1`) that a unit compiles here alone exactly when it fell back to local after the whole fleet claim window, so the broker admits it under the memory warden instead of refusing it as beyond the host.
 * @see ../../📜️script.ts
 * @see ../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧬️schema/🔣️.json (`AdmitRequestV1.alone`) */
import {readFileSync} from "node:fs";
import {fileURLToPath} from "node:url";
import {expect,test} from "bun:test";

test("the compiler environment carries the alone flag only after the beyond-host fallback",()=>{
 const source=readFileSync(fileURLToPath(new URL("../../📜️script.ts",import.meta.url)),"utf8");
 expect(source).toContain('...alone?{SEMIO_RUSTC_UNIT_ALONE:"1"}:{}');
 expect(source).toMatch(/answer\.reason==="beyond-host-local"\)\{alone=true;/u);
 expect(source.split("alone=true").length-1).toBe(1);
});
