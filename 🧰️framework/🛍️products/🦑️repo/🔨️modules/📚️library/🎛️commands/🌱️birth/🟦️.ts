import { rootDevBrowserFreshCapabilitiesV1 } from "../🛠️dev/🌱️birth/🌐️browser/🟦️.ts";
import { rootDevHubFreshCapabilitiesV1, rootDevMcpFreshCapabilitiesV1, rootDevPlaygroundFreshCapabilitiesV1, rootDevProcessMatrixFreshCapabilitiesV1, rootDevTimeTravelFreshCapabilitiesV1 } from "../🛠️dev/🌱️birth/🟦️.ts";
import { playgroundDefersRootCapacityV1, rootDevPlaygroundRequestV1 } from "../🛠️dev/🌱️birth/📨️playground-request/🟦️.ts";
import { rootTestBuildArgumentsV1, rootTestFreshCapabilitiesV1 } from "../🧪️test/🌱️birth/🟦️.ts";
import type { NativeBuildCallerCapabilitiesV1 } from "../../🏗️build/📥️caller/📋️contract/🟦️.ts";
import { rootNormsReleaseFreshCapabilitiesV1 } from "./📕️norms/🟦️.ts";
import { refuseBirthV1 } from "./📖️texts/🟦️.ts";
import { SCRIPT_PROCESS_INVOCATION_ENV } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";

/** 🌱️ Resolves a fresh playground's first stage before its root capacity request. */
export async function prepareRootPlaygroundBirthV1<T>(argv:readonly string[],environment:NodeJS.ProcessEnv,resolve:()=>Promise<T>):Promise<T|undefined>{
  return environment[SCRIPT_PROCESS_INVOCATION_ENV] === undefined && rootDevPlaygroundRequestV1(argv) !== null ? await resolve() : undefined;
}

/** ⏳️ Lets independently admitted live browser stages finish before booking the serving process. */
export function rootPlaygroundDefersCapacityV1(argv: readonly string[]): boolean {
  return playgroundDefersRootCapacityV1(rootDevPlaygroundRequestV1(argv));
}

/** 🧭️ Composes owned command birth declarations only for genuinely fresh invocations. */
export async function rootCommandFreshCapabilitiesV1(root: string, argv: readonly string[], environment: Record<string, string | undefined>): Promise<Readonly<Record<string, unknown>> | NativeBuildCallerCapabilitiesV1> {
  const original = await rootDevTimeTravelFreshCapabilitiesV1(root, argv, environment);
  if (original) {
    if (environment.SEMIO_SCRIPT_CAPABILITIES !== undefined || argv.some(word => word === "--help" || word === "-h")) return original;
    const effective = {...environment, SEMIO_BUILD_MODE: original.buildMode};
    if (!rootTestBuildArgumentsV1(argv, [], effective)) return original;
    const child = await rootTestFreshCapabilitiesV1(root, argv, effective);
    if (!("native" in child)) return original;
    if (child.tool !== original.tool || child.buildMode !== original.buildMode || JSON.stringify(child.native) !== JSON.stringify(original.native)) throw refuseBirthV1("invalid","birth.same-original-native-gateway-resources-required");
    const launches = new Map([...original.launches, ...(child.launches as readonly (readonly string[])[])].map(launch => [JSON.stringify(launch), launch]));
    return {...original, launches: [...launches.values()]};
  }
  return await rootDevBrowserFreshCapabilitiesV1(root, argv, environment)
    ?? await rootDevMcpFreshCapabilitiesV1(root, argv, environment)
    ?? await rootDevPlaygroundFreshCapabilitiesV1(root, argv, environment)
    ?? await rootDevHubFreshCapabilitiesV1(root, argv, environment)
    ?? await rootDevProcessMatrixFreshCapabilitiesV1(root, argv, environment)
    ?? await rootNormsReleaseFreshCapabilitiesV1(root, argv, environment)
    ?? await rootTestFreshCapabilitiesV1(root, argv, environment);
}

/** 🔁️ Retries held-source playgrounds and component descriptions within the current process. */
export function rootCommandRetriesFreshBuildV1(argv:readonly string[]):boolean {
  return rootDevPlaygroundRequestV1(argv)?.sourceCut === true || argv[0] === "components" && argv[1] === "describe" && argv.length > 2;
}
