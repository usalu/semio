import {doctorPortsV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🩺️doctor/🔌️ports/🟦️.ts";
import {DOCTOR_PROBES_V1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🩺️doctor/🔎️probes/🟦️.ts";
import {DOCTOR_POLICY_V1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🩺️doctor/🟦️.ts";
const root=process.cwd(),ports=doctorPortsV1(root,{signal:new AbortController().signal});
const optional=ports.optional;
for(const name of ["tools","sessions-core","sessions-build","typecheck","replica-backlog","fleet-store"] as const){const t=performance.now();await optional(name);console.error("import",name,Math.round(performance.now()-t));}
for(const probe of DOCTOR_PROBES_V1){
 const t=performance.now();
 try{await probe.read(ports,{policy:DOCTOR_POLICY_V1,known:new Set(),libraryRoot:root+"/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/",deadlineMs:Date.now()+8000,requested:new Set()} as never);}catch(e){console.error("fail",String(e).slice(0,100));}
 console.error(probe.area,Math.round(performance.now()-t));
}
