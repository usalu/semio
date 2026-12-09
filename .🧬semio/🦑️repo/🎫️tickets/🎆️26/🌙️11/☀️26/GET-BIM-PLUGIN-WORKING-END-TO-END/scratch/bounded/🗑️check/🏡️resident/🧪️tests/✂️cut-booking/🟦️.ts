/** ✂️ Contract: a refusal of the capacity gate cuts the work deeper and books what the cut needs, down to one owner per batch; equal to the Python oracle.
 * @see ../../🏗️composition/🌐️host/👷️slice-pool/🧱️limit/🟨️.mjs `sliceCutBookingV1` */
import{expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{fileURLToPath}from"node:url";
import{sliceCutBookingV1}from"/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END/scratch/bounded/🗑️check/🏡️resident/🏗️composition/🌐️host/👷️slice-pool/🧱️limit/🟨️.mjs";
import cases from"/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END/scratch/bounded/🗑️check/🏡️resident/🧪️tests/✂️cut-booking/🔣️.json";

test("the cut booking equals the Python oracle and the vectors",()=>{
 const run=spawnSync("python3",["-I",fileURLToPath(new URL("./🐍️.py",import.meta.url))],{input:JSON.stringify(cases),encoding:"utf8"});expect(run.status,run.stderr).toBe(0);
 const expected=JSON.parse(run.stdout) as number[];
 cases.cases.forEach((item,at)=>{
  const got=sliceCutBookingV1({megabytes:item.megabytes,level:item.level,from:item.from,floorMegabytes:cases.floorMegabytes});
  expect(got,item.name).toBe(expected[at]!);expect(got,item.name).toBe(item.expect);
 });
});
