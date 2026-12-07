import {createHash} from "node:crypto";
import {pathToFileURL} from "node:url";

const expected="c2932adbf10824947e184ad4653cbd0551bbb40590ba808099675fa72d46afed";
const layoutOriginal='const layout = serveInstanceLayoutV1(root, lease.owner, "sourcing", "prototype");';
const original='const serving = listServeInstancesV1(root, "prototype").filter(lease => lease.variant === "sourcing" && lease.origin === url.origin && lease.state === "serving");\nassert.equal(serving.length, 1, "Expected one live Sourcing lease for the ready HTTP endpoint");\nconst [lease] = serving;';

/** 🧬 Binds the preserved checker bytes and substitutes only its lease acquisition. */
export function prepareServeLeaseCheckerV1(source:string,generatedDir:string,helperPath:string,sourceDigest?:string):string{
 if(sourceDigest!==undefined&&!/^[0-9a-f]{64}$/.test(sourceDigest))throw Error("Invalid source cut digest");
 if(createHash("sha256").update(source).digest("hex")!==expected||source.split(original).length!==2||source.split("import.meta.dir").length!==2||source.split(layoutOriginal).length!==2)throw Error("Preserved browser checker changed");
 const cut=sourceDigest===undefined?"":`const sourceCut = {version: 1, sourceDigest: ${JSON.stringify(sourceDigest)}};\n`;
 const list=sourceDigest===undefined?'listServeInstancesV1(root, "prototype")':'listServeInstancesV1(root, "prototype", undefined, sourceCut)';
 const replacement=`${cut}const {waitForOneServeLeaseV1} = await import(${JSON.stringify(pathToFileURL(helperPath).href)});\nconst lease = await waitForOneServeLeaseV1(() => ${list}.filter(lease => lease.variant === "sourcing" && lease.origin === url.origin && lease.state === "serving"), {timeoutMs: 30000, intervalMs: 250});`;
 return source.replace(original,replacement).replace(layoutOriginal,sourceDigest===undefined?layoutOriginal:'const layout = serveInstanceLayoutV1(root, lease.owner, "sourcing", "prototype", sourceCut);').replace("import.meta.dir",JSON.stringify(generatedDir));
}
