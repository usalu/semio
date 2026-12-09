import {posix,win32,join} from "node:path";
import {existsSync,mkdirSync} from "node:fs";
import {fileURLToPath} from "node:url";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import { refuseBuildV1 } from "../../📖️texts/🟦️.ts";

const protocol=schema.definitions.Protocol.const;
let sequence=0;

/** 📊️ Returns only the fixed CPU profiler flags for one explicit, bounded diagnostic request. */
export function repoCpuProfileArgumentsV1(environment,context){
 const wire=environment[protocol.environmentVariable];
 if(wire===undefined)return Object.freeze([]);
 if(typeof wire!=="string"||Buffer.byteLength(wire)>protocol.maximumRequestBytes)throw refuseBuildV1("invalid","profile.bounded-cpu-profile-request-required");
 const request=JSON.parse(wire);
 if(!request||typeof request!=="object"||Array.isArray(request)||Object.keys(request).sort().join(",")!=="directory,version"||request.version!==schema.definitions.Request.properties.version.const)throw refuseBuildV1("invalid","profile.closed-cpu-profile-request-required");
 const directory=request.directory,system=context.platform==="win32"?win32:posix;
 if(!["linux","darwin","win32"].includes(context.platform)||!Number.isSafeInteger(context.pid)||context.pid<1||context.pid>protocol.maximumProcessId||!Number.isSafeInteger(context.sequence)||context.sequence<1||context.sequence>protocol.maximumSequence)throw refuseBuildV1("invalid","profile.finite-cpu-profile-process-identity-required");
 if(typeof directory!=="string"||!system.isAbsolute(directory)||system.resolve(directory)!==directory||directory.includes("\0"))throw refuseBuildV1("invalid","profile.explicit-canonical-cpu-artifact-directory-required");
 const name="repo-"+context.pid+"-"+context.sequence+protocol.artifactSuffix;
 if(system.join(directory,name).length>protocol.maximumPathCharacters)throw refuseBuildV1("invalid","profile.bounded-cpu-profile-output-path-required");
 return Object.freeze([protocol.enabledFlag,protocol.intervalFlag+"="+protocol.samplingIntervalMicroseconds,protocol.directoryFlag+"="+directory,protocol.nameFlag+"="+name]);
}

/** 📁️ Prepares the caller's explicit diagnostic directory before the qualified driver starts its captured command. */
export function prepareRepoCpuProfileArgumentsV1(environment){
 const args=repoCpuProfileArgumentsV1(environment,{platform:process.platform,pid:process.pid,sequence:sequence+1});
 if(!args.length)return args;
 const directory=args[2].slice(protocol.directoryFlag.length+1),name=args[3].slice(protocol.nameFlag.length+1);
 mkdirSync(directory,{recursive:true});
 if(existsSync(join(directory,name)))throw refuseBuildV1("invalid","profile.fresh-cpu-profile-output-required");
 sequence++;
 return args;
}

/** 🍞️ Selects the fixed sampler preload because Bun test does not emit CLI CPU profiles. */
export function prepareRepoCpuTestProfileArgumentsV1(environment){
 const enabled=repoCpuProfileArgumentsV1(environment,{platform:process.platform,pid:process.pid,sequence:sequence+1});if(!enabled.length)return Object.freeze([]);
 const entry=fileURLToPath(new URL("./🍞️bun/📜️script.mjs",import.meta.url));if(entry.length>protocol.maximumPathCharacters)throw refuseBuildV1("invalid","profile.bounded-cpu-sampler-source-path-required");return Object.freeze([protocol.testPreloadFlag,entry]);
}
