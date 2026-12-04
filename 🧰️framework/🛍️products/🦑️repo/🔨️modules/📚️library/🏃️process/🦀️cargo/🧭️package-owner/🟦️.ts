import {join} from "node:path";
import {rustReadCratesV1,type RustCrateRowV1} from "../../../🏗️build/🦀️rust-change/🧭️ownership/🟦️.ts";

/** 🧲️ The package names a Cargo request selects (`-p x`, `-px`, `--package x`, `--package=x`, up to `--`); a version suffix (`name@1.2.3`) is dropped and a glob selector is left to Cargo. */
export function cargoSelectedPackagesV1(cargo:readonly string[]):readonly string[]{
 const names:string[]=[];
 for(let index=1;index<cargo.length&&cargo[index]!=="--";index++){
  const word=cargo[index]!,value=word==="-p"||word==="--package"?cargo[++index]:word.startsWith("--package=")?word.slice(10):word.startsWith("-p")&&!word.startsWith("--")?word.slice(2):undefined;
  if(value!==undefined&&value!==""&&!/[*?[]/u.test(value))names.push(value.split("@")[0]!);
 }
 return names;
}

/** 🧭️ The Cargo request with the manifest of the one workspace that owns every selected package, found in the Rust ownership graph (any workspace of the checkout, no graph plan); a request with `--manifest-path`, without a selector, or whose selectors the graph does not know (dependencies from a registry) stays as it is, and packages of different workspaces are refused.
 * @see ../../../🏗️build/🦀️rust-change/🧭️ownership/🟦️.ts */
export function cargoOwnedRequestV1(root:string,cargo:readonly string[],crates?:ReadonlyMap<string,RustCrateRowV1>,discover:typeof rustReadCratesV1=rustReadCratesV1):readonly string[]{
 const head=cargo.indexOf("--")<0?cargo:cargo.slice(0,cargo.indexOf("--"));
 if(head.some(word=>word==="--manifest-path"||word.startsWith("--manifest-path=")))return cargo;
 const names=new Set(cargoSelectedPackagesV1(cargo));if(names.size===0)return cargo;
 const workspaces=new Map<string,Set<string>>();
 for(const row of (crates??discover(root)).values())if(names.has(row.name))workspaces.set(row.name,new Set([...workspaces.get(row.name)??[],row.workspace]));
 const owners=new Set([...workspaces.values()].flatMap(set=>[...set]));
 if(owners.size===0)return cargo;
 const ambiguous=[...workspaces].find(([,set])=>set.size>1);
 if(ambiguous)throw Error(`Cargo package ${ambiguous[0]} is defined in ${ambiguous[1].size} workspaces (${[...ambiguous[1]].sort().join(", ")}); select one with --manifest-path / Das Cargo-Paket ${ambiguous[0]} ist in ${ambiguous[1].size} Workspaces definiert (${[...ambiguous[1]].sort().join(", ")}); eines mit --manifest-path wählen`);
 if(owners.size>1)throw Error(`Cargo packages ${[...names].join(", ")} belong to different workspaces (${[...owners].sort().join(", ")}); run each workspace separately / Die Cargo-Pakete ${[...names].join(", ")} gehören zu verschiedenen Workspaces (${[...owners].sort().join(", ")}); jeden Workspace einzeln ausführen`);
 return [cargo[0]!,"--manifest-path",join(root,[...owners][0]!),...cargo.slice(1)];
}
