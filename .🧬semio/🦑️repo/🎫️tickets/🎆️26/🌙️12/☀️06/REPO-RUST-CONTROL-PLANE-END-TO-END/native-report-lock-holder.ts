import {preparePersistentPhysicalLockV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🔒️leases/📁️physical/🟦️.ts";

const writer=preparePersistentPhysicalLockV1(process.argv[2]!);
try{
  if(!writer.tryLock())throw Error("Unable to hold the private writer lock");
  writer.verify();
  console.log("script-report-writer-ready");
  for await(const _ of Bun.stdin.stream())break;
}finally{writer.close();}
