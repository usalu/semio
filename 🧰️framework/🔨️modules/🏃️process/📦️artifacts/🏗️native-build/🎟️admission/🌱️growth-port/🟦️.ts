import type {GrantGrowthPortV1} from "../🟦️.ts";

/** 🌱️ The host-capacity growth port of this environment: every broker that runs under a verified parent grant starts with it (or with a port its caller injects), so a unit above the grant is grown, queued for a larger machine or run alone, and never refused as a parent-memory shortfall while the host could hold it. It lives beside the admission module, not in it: the compiler wrapper loads the admission module, and a host-capacity import there would seal the whole capacity gate into every wrapper snapshot.
 * @see ../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🟦️.ts (`createGrantGrowthPortV1`) */
export async function grantGrowthPortV1(environment:NodeJS.ProcessEnv|Readonly<Record<string,string|undefined>>):Promise<GrantGrowthPortV1>{
 return(await import("../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🟦️.ts")).createGrantGrowthPortV1({environment:environment as NodeJS.ProcessEnv});
}
