import {checkResourceLeaseControl,requireMaterializedPathV1,type ResourceLeaseControl} from "../../../🔒️leases/🟦️.ts";
import {validateJsonSchemaSubset} from "../../../../🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {posix,win32} from "node:path";
import type {CargoCompilationUnitV1} from "../🕸️units/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with { type: "json" };
import { refuseNativeBuildV1 } from "../📖️texts/🟦️.ts";
type Unit=Pick<CargoCompilationUnitV1,"packageName"|"name"|"platform"|"profileName"|"kind"|"operation">;
const policy=schema.definitions.Policy.const;
/** 📏️ The maximum UTF-16 length of one materialized path, owned by the path-envelope policy schema. */
export const cargoMaximumPathCharactersV1:number=policy.maximumCharacters;
/** 🧮️ The paths one validated unit produces below one build directory; no validation, no ordering, so a bulk caller pays only for the joins. */
export function cargoCompilerUnitPathsV1(buildDirectory:string,unit:Readonly<Unit>,flavor:"posix"|"win32",paths:Set<string>=new Set<string>()):Set<string>{
 const path=flavor==="win32"?win32:posix,hash="0".repeat(policy.fingerprintCharacters),recipe="0".repeat(policy.recipeCharacters),codegen="0".repeat(policy.codegenUnitCharacters),disambiguator="0".repeat(policy.codegenDisambiguatorCharacters);
 const target=unit.platform?(path.isAbsolute(unit.platform)?path.basename(unit.platform).replace(/\.json$/u,""):unit.platform):"";if(target==="."||target===".."||/[\\/\0]/u.test(target))throw refuseNativeBuildV1("invalid","path-envelope.one-selected-cargo-target-directory-required");const profile=["dev","test"].includes(unit.profileName)?"debug":unit.profileName,name=unit.name.replaceAll("-","_"),out=path.join(buildDirectory,target,profile,"build",unit.packageName,hash,"out");
  for(const extension of policy.extensions){paths.add(path.join(out,"lib"+name+"-"+hash+"."+extension));paths.add(path.join(buildDirectory,"t",recipe,target,profile,"lib"+name+"."+extension));}
  const stem=name+"-"+hash,session="s-"+"0".repeat(policy.incrementalTimestampCharacters)+"-"+disambiguator+"-"+"0".repeat(policy.incrementalSessionCharacters);paths.add(path.join(buildDirectory,target,profile,"incremental",name+"-"+"0".repeat(policy.incrementalCrateCharacters),session,codegen+".o"));
  for(const file of[stem+"."+codegen+"."+disambiguator+".rcgu.no-opt.bc","0".repeat(16)+"-"+stem+"."+name+"."+"0".repeat(policy.wholeCodegenHashCharacters)+"-cgu."+"0".repeat(policy.wholeCodegenIndexCharacters)+".rcgu.thin-lto-after-rename.bc"])paths.add(path.join(buildDirectory,policy.temporaryDirectory,"u".repeat(policy.temporaryAttemptCharacters),file.slice(0,policy.temporaryFileCharacters)));
  for(const extension of["","exe","pdb"])paths.add(path.join(buildDirectory,"t",recipe,target,profile,unit.name+(extension?"."+extension:"")));
 return paths;
}
/** 📏️ Models every selected Cargo metadata, native-library and incremental suffix below the unit directory, and every codegen temporary below the lane temporary directory that the compiler wrapper hands to `-Z temps-dir`, before compiler writes. */
export function cargoCompilerIntermediatePathsV1(buildDirectory:string,units:readonly unknown[],flavor:"posix"|"win32"=process.platform==="win32"?"win32":"posix"):readonly string[]{
 const paths=new Set<string>();
 for(const value of units){if(!value||typeof value!=="object"||Array.isArray(value))throw refuseNativeBuildV1("invalid","path-envelope.complete-selected-cargo-path-unit-required");const source=value as Record<string,unknown>,projected={packageName:source.packageName,name:source.name,platform:source.platform,profileName:source.profileName,kind:source.kind,operation:source.operation};if(validateJsonSchemaSubset(schema.definitions.Unit,projected,schema).length)throw refuseNativeBuildV1("invalid","path-envelope.closed-selected-cargo-path-unit-required");const unit=projected as Unit;if(["build-script-run","documentation"].includes(unit.kind)||["doc","doctest","run-custom-build"].includes(unit.operation))continue;for(const value of[unit.packageName,unit.name,unit.profileName])if(!value||value==="."||value===".."||/[\\/\0]/u.test(value))throw refuseNativeBuildV1("invalid","path-envelope.closed-selected-cargo-path-component-required");
  cargoCompilerUnitPathsV1(buildDirectory,unit,flavor,paths);
 }
 return Object.freeze([...paths].sort());
}
/** 🚧️ Refuses either portable character measure over the unchanged materialized-path bound. */
export function requireCargoSelectedPathEnvelopeV1(buildDirectory:string,units:readonly unknown[],flavor:"posix"|"win32"=process.platform==="win32"?"win32":"posix"):readonly string[]{const paths=cargoCompilerIntermediatePathsV1(buildDirectory,units,flavor);for(const path of paths)if(path.includes("\0")||path.length>policy.maximumCharacters||[...path].length>policy.maximumCharacters)throw refuseNativeBuildV1("invalid","path-envelope.selected-cargo-compiler-path-exceeds-256-characters",{path:String(path)});return paths;}

/** 🧵️ Checks one selected unit at a time under the received control before any compiler writer runs. */
export async function requireCargoSelectedPathEnvelopeControlledV1(buildDirectory:string,units:readonly unknown[],control:ResourceLeaseControl):Promise<void>{
 const started=performance.now(),failures=new Set<string>();let refusedUnits=0;checkResourceLeaseControl(control);if(!control.publish||!control.yieldContinuation)throw refuseNativeBuildV1("invalid","path-envelope.issued-cargo-path-validation-progress-required");
 for(let index=0;index<units.length;index++){checkResourceLeaseControl(control);const paths=cargoCompilerIntermediatePathsV1(buildDirectory,[units[index]]),invalid=paths.filter(path=>path.includes("\0")||path.length>policy.maximumCharacters||[...path].length>policy.maximumCharacters).sort((a,b)=>b.length-a.length||a.localeCompare(b));if(invalid.length){refusedUnits++;if(failures.size<policy.maximumDiagnosticPaths)failures.add(invalid[0]!);}else for(const path of paths)requireMaterializedPathV1(path);if((index+1)%32===0){await control.publish({resource:"cargo:path-envelope",mode:"shared",elapsedMs:performance.now()-started});checkResourceLeaseControl(control);await control.yieldContinuation();}}
 checkResourceLeaseControl(control);if(refusedUnits)throw refuseNativeBuildV1("invalid","path-envelope.selected-cargo-compiler-path-exceeds-256-characters-5bf82e",{refusedUnits:String(refusedUnits),maximumDiagnosticPaths:String(policy.maximumDiagnosticPaths),value:[...failures].join("\n")});
}
