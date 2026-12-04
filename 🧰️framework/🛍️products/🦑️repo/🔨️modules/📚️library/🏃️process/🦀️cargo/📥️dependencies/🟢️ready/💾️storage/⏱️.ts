import type {RepoProfileV1} from "../../../../../🏗️build/⏱️profile/🟨️.mjs";

/** ⏱️ Times one aggregate integrity check and its mandatory memo flush without changing either result. */
export async function profileRegistryIntegrityV1<T>(profile:RepoProfileV1,integrity:()=>Promise<T>,flush:()=>void):Promise<T>{
 try {
  return await profile.phase("cargo.registry.source-integrity",integrity);
 } finally {
  profile.phase("cargo.registry.memo-flush",flush);
 }
}
