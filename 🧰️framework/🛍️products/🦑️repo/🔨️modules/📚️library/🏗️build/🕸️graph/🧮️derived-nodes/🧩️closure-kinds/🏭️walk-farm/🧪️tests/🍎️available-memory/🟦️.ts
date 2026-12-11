/** 🍎️ Contract: a farm is sized from the memory a new process can get (the one host reader `hostAvailableBytesV1`, whose macOS, Linux and Windows readings and fixtures are tested under host-capacity), not from the free page count: on a busy darwin machine free pages are a few hundred megabytes while inactive file cache is gigabytes, and a farm sized from the free count was never started, so every owner was discovered one after the other.
 * @see ../../🟨️.mjs
 * @see ../../../../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🔋️available/🟦️.ts */
import {expect,test} from "bun:test";
import {createHostAvailableBytesV1} from "../../../../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📡️sampling/🟦️.ts";
import {walkFarmCapacityV1,walkFarmSizeV1} from "../../🟨️.mjs";
import fixture from "./🔣️.json" with {type:"json"};

test("the farm capacity of this process is the host available memory, never the free page count alone",()=>{
 const capacity=walkFarmCapacityV1();
 expect(Number.isFinite(capacity.availableBytes)).toBe(true);
 expect(capacity.availableBytes).toBeGreaterThan(0);
});

test("a busy darwin machine reads its reclaimable cache: the shared reader gives children where the free count gave none",()=>{
 const read=createHostAvailableBytesV1({platform:"darwin",run:()=>fixture.text,pressure:()=>"1",total:()=>32*1024*1048576,environment:{},now:()=>0})();
 expect(Math.abs(read!-fixture.expectedBytes)).toBeLessThan(16*1048576);
 expect(walkFarmSizeV1({cpus:10,availableBytes:fixture.freeBytes})).toBe(fixture.sizeWithFreeOnly);
 expect(walkFarmSizeV1({cpus:10,availableBytes:read!})).toBe(fixture.sizeWithAvailable);
});
