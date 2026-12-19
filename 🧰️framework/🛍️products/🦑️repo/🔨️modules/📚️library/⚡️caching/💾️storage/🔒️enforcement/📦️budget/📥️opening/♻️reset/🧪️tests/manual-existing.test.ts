import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";

test("reset progress names the opening before the retirement reservations are read and the retirement after",()=>{
 const source=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),start=source.indexOf('await progress("opening")'),reservation=source.indexOf("repositoryCacheRetirementReservationsV1(",start),retired=source.indexOf('await progress("retired")',reservation);
 expect(start).toBeGreaterThan(0);expect(reservation).toBeGreaterThan(start);expect(retired).toBeGreaterThan(reservation);
});
