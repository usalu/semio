import {createHash} from "node:crypto";
import {pathToFileURL} from "node:url";

const expected="c2932adbf10824947e184ad4653cbd0551bbb40590ba808099675fa72d46afed";
const original='const serving = listServeInstancesV1(root, "prototype").filter(lease => lease.variant === "sourcing" && lease.origin === url.origin && lease.state === "serving");\nassert.equal(serving.length, 1, "Expected one live Sourcing lease for the ready HTTP endpoint");\nconst [lease] = serving;';

/** 🧬 Binds the preserved checker bytes and substitutes only its lease acquisition. */
export function prepareServeLeaseCheckerV1(source:string,generatedDir:string,helperPath:string):string{
 if(createHash("sha256").update(source).digest("hex")!==expected||source.split(original).length!==2||source.split("import.meta.dir").length!==2)throw Error("Preserved browser checker changed");
 const replacement=`const {waitForOneServeLeaseV1} = await import(${JSON.stringify(pathToFileURL(helperPath).href)});\nconst lease = await waitForOneServeLeaseV1(() => listServeInstancesV1(root, "prototype").filter(lease => lease.variant === "sourcing" && lease.origin === url.origin && lease.state === "serving"), {timeoutMs: 30000, intervalMs: 250});`;
 return source.replace(original,replacement).replace("import.meta.dir",JSON.stringify(generatedDir));
}
