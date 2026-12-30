/** 🏗️ One real build under the disk booking of the stage: the stage's admission as the outer layer with this machine's real capacity folder and disk ledger, live's `repo cargo check` inside its grant. Prints the ledger before, during and after, and what the booking wrote down. Usage: bun disk-booking-real-build.ts <mirror of the stage> <crate>. Works in the checkout it is started in. */
import {existsSync,readFileSync} from "node:fs";
import {join} from "node:path";
const [mirror,crate]=process.argv.slice(2) as [string,string],host=join(mirror,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity"),process_=join(mirror,"🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity");
const {withBuildCapacityV1}=await import(join(host,"🟦️.ts")),{liveDiskReservationsV1,DISK_RESERVATION_POLICY_V1}=await import(join(process_,"💽️disk-reservations/🟦️.ts")),{hostCapacityDirectoryV1}=await import(join(process_,"🎫️gate/📖️status/🟦️.ts"));
const environment={...process.env} as NodeJS.ProcessEnv,directory=hostCapacityDirectoryV1(environment) as string,record=join(directory,DISK_RESERVATION_POLICY_V1.directory,"disk-booking-verdicts.jsonl"),began=Date.now();
const lines=()=>existsSync(record)?readFileSync(record,"utf8").trimEnd().split("\n"):[],known=lines().length;
const show=(moment:string)=>{const rows=liveDiskReservationsV1(directory,Date.now()) as readonly Readonly<Record<string,unknown>>[];console.log(`[ledger] ${moment}, ${Math.round((Date.now()-began)/1000)} s: ${rows.length} booked`,JSON.stringify(rows).slice(0,900));return rows;};
if(crate==="--load"){show("only loaded");console.log("[loaded]",typeof withBuildCapacityV1,directory);process.exit(0);}
const before=show("before"),args=["cargo","check","-p",crate];
let mine:unknown,inside=0,ended=0;
const code=await withBuildCapacityV1(args,environment,async()=>{
 mine=environment.SEMIO_HOST_CAPACITY_DISK_RESERVATION;const rows=show("during");inside=rows.filter(row=>row.id===mine&&row.startedMs!==undefined).length;
 const child=Bun.spawn(["repo","cargo","--store=shared","--configuration=prototype","--language=en","--",...args.slice(1),"--locked"],{env:{...environment},stdio:["ignore","inherit","inherit"],timeout:1320000,killSignal:"SIGTERM"});
 return ended=await child.exited;
},{directory,exitCode:()=>ended});
const after=show("after"),said=lines().slice(known);console.log("[record]",said.length,said.join("\n"));
const left=after.filter(row=>row.id===mine).length,verdict={build:code,booked:mine!==undefined,running:inside===1,givenBack:left===0,recorded:said.length};
console.log("[verdict]",JSON.stringify(verdict),"rows before",before.length,"after",after.length);
process.exit(code===0&&verdict.booked&&verdict.running&&verdict.givenBack?0:1);
