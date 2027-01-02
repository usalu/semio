import type { NativeBuildCallerCapabilitiesV1 } from "../../../🏗️build/📥️caller/📋️contract/🟦️.ts";
import { refuseBirthV1 } from "../📖️texts/🟦️.ts";

/** 📕️ Issues the exact native caller for one declared Norms release stage. */
export async function rootNormsReleaseFreshCapabilitiesV1(root: string, argv: readonly string[], environment: NodeJS.ProcessEnv): Promise<NativeBuildCallerCapabilitiesV1 | null> {
  if (argv[0] !== "dev" || argv[1] !== "norms-release") return null;
  const { normsReleaseRequestV1 } = await import("../../../../../../../../🏢️semio-tech/📕️norms/🚪️release-command/🟦️.ts");
  if (!normsReleaseRequestV1(argv.slice(2))) throw refuseBirthV1("usage", "birth.norms-release-usage");
  if (environment.SEMIO_BUILD_MODE !== undefined && environment.SEMIO_BUILD_MODE !== "release") {
    throw refuseBirthV1("invalid", "birth.norms-release-mode-required");
  }
  const effective = { ...environment, SEMIO_BUILD_MODE: "release" };
  const [{ createNativeBuildCallerCapabilitiesV1, readBuildAuthoringCapabilitiesV1 }, { parseBuildInvocationV1 }] = await Promise.all([
    import("../../../🏗️build/📥️caller/🟦️.ts"),
    import("../../../🏗️build/🧭️invocation/🟦️.ts"),
  ]);
  const { tool } = parseBuildInvocationV1([], effective);
  const capabilities = environment.SEMIO_SCRIPT_CAPABILITIES === undefined
    ? createNativeBuildCallerCapabilitiesV1(root, argv, tool, effective)
    : readBuildAuthoringCapabilitiesV1(root, argv, tool, JSON.parse(environment.SEMIO_SCRIPT_CAPABILITIES), effective);
  if (capabilities.buildMode !== "release") throw refuseBirthV1("invalid", "birth.norms-release-mode-required");
  return capabilities;
}
