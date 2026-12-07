import {dirname,isAbsolute,join,relative,resolve,sep} from "node:path";

/** 🧭️ Registry packages contribute their own manifest, not host ancestors, to Cargo provenance. */
export function cargoProvenanceAncestorRootsV1(cwd:string,manifests:Iterable<string>,cargoHome:string):string[]{
 const registry=resolve(cargoHome,"registry","src"),roots=new Set([resolve(cwd)]);
 for(const manifest of manifests){const path=resolve(manifest),tail=relative(registry,path);if(tail!==""&&!isAbsolute(tail)&&tail!==".."&&!tail.startsWith(".."+sep))continue;roots.add(dirname(path));}
 return [...roots];
}
