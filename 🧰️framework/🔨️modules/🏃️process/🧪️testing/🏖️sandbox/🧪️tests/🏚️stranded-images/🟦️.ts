/** 🏚️ Contract: an image left attached below a sandbox parent by a dead run is stranded and detached; one whose owner process lives, one in a unit younger than the grace period without an owner, and one outside the root are left alone. The table is language-agnostic.
 * @see ../../🖼️images/🟦️.ts */
import {expect,test} from "bun:test";
import fixtures from "./🧫️fixtures/🔣️.json" with {type:"json"};
import {strandedDiskImagesV1} from "../../🖼️images/🟦️.ts";

test("the shared table names the stranded images",()=>{
 const units=fixtures.units as Record<string,{pid?:number;ageMilliseconds:number}>,got=strandedDiskImagesV1("/r",fixtures.attached,unit=>units[unit]!,pid=>fixtures.alive.includes(pid),fixtures.graceMilliseconds);
 expect(got.map(row=>row.image)).toEqual(fixtures.stranded);
});
