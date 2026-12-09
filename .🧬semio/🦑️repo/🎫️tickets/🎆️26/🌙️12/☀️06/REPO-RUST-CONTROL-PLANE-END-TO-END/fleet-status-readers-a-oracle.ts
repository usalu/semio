import {readFleetCapacityV1,readFleetLeasesV1,readFleetSchedulerV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/📥️readers/🟦️.ts";

const now=Number(process.env.ORACLE_NOW??Date.now()),context={root:process.cwd(),environment:process.env,language:(process.env.ORACLE_LANG??"en") as "en"|"de",now:()=>now};
const readers={leases:readFleetLeasesV1,capacity:readFleetCapacityV1,scheduler:readFleetSchedulerV1} as const;
const name=process.argv[2] as keyof typeof readers;
console.log(JSON.stringify(await readers[name](context),null,2));
