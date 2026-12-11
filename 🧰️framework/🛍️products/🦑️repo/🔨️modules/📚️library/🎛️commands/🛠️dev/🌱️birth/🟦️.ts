import schema from "./🧬️schema/🔣️.json" with { type: "json" };
import type { NativeBuildCallerCapabilitiesV1 } from "../../../🏗️build/📥️caller/📋️contract/🟦️.ts";
import { validateJsonSchemaSubset } from "../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import { MCP_BINARY_TARGET, MCP_STDIO_BUILD_MODE_V1, mcpStagingTargetV1 } from "../../../../../../💻️os/🔨️modules/🌉️mcp/📦️binary/🎯️staging/🟦️.ts";
import { readBuildMode, type BuildMode } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎚️mode/🟦️.ts";
import stagingSchema from "../../../../../../💻️os/🔨️modules/🌉️mcp/📡️stdio/🏗️staging/🧬️schema/🔣️.json" with { type: "json" };
import { rootDevPlaygroundPreparedChildV1, rootDevPlaygroundRequestV1 } from "./📨️playground-request/🟦️.ts";
import { refuseDevV1 } from "../📖️texts/🟦️.ts";

const protocol = schema.$defs.Protocol.const;
const generatedOwners = stagingSchema.definitions.Producer.const.prerequisites.map(row => Object.freeze(["run", row.target, protocol.outputFlag]));

/** 🧭️ The launcher's build mode for an environment: exactly what `servePublishedMcpStdioV1` derives from the issued invocation. */
export const rootDevMcpBuildModeV1 = (environment: Readonly<Record<string, string | undefined>>): BuildMode => readBuildMode(environment.SEMIO_BUILD_MODE ?? MCP_STDIO_BUILD_MODE_V1);

/** 🌱️ Declares only the native gateway and explicit catalog descendants of the canonical OS MCP launch, mode-suffixed exactly as the launcher stages them. */
export function rootDevMcpBuildRequestsV1(argv: readonly string[], mode: BuildMode): readonly (readonly string[])[] | null {
  if (!protocol.prefix.every((word, index) => argv[index] === word) || argv.some(word => protocol.helpFlags.includes(word))) return null;
  const targets = [MCP_BINARY_TARGET], at = argv.indexOf(protocol.catalogFlag, protocol.prefix.length);
  if (at >= 0) {
    const target = argv[at + 1];
    if (argv.indexOf(protocol.catalogFlag, at + 1) >= 0 || validateJsonSchemaSubset(schema.$defs.Target, target).length) throw refuseDevV1("failed","birth.catalog-target-requires-one-declared-build-target");
    targets.push(target!);
  }
  return Object.freeze([...new Set(targets)].map(target => Object.freeze(["run", mcpStagingTargetV1(target, mode), protocol.outputFlag])));
}

/** 🎟️ Issues native resource DATA and exact descendant declarations before the canonical dev invocation is born. */
export async function rootDevMcpFreshCapabilitiesV1(root: string, argv: readonly string[], environment: Record<string, string | undefined>): Promise<Readonly<Record<string, unknown>> | null> {
  const mode = rootDevMcpBuildModeV1(environment), requests = rootDevMcpBuildRequestsV1(argv, mode);
  if (!requests) return null;
  const { issueRepositoryScriptProvidersV1 } = await import("../../../🏃️process/🔌️providers/🟦️.ts");
  const { createBuildBootstrapCapabilitiesV1 } = await import("../../../🏗️build/📥️caller/📤️child/🟦️.ts");
  const { createNativeBuildCallerCapabilitiesV1 } = await import("../../../🏗️build/📥️caller/🟦️.ts");
  issueRepositoryScriptProvidersV1(environment);
  const descendants = await Promise.all(requests.map(request => createBuildBootstrapCapabilitiesV1(root, request, environment)));
  const first = descendants[0]!, original = createNativeBuildCallerCapabilitiesV1(root, argv, first.tool, { ...environment, SEMIO_BUILD_MODE: first.buildMode });
  const launches = new Map(original.launches.map(launch => [JSON.stringify(launch), launch]));
  for (const request of generatedOwners) launches.set(JSON.stringify(["repo", ...request]), ["repo", ...request]);
  for (const child of descendants) {
    if (child.tool !== original.tool || child.buildMode !== original.buildMode || child.buildMode !== mode || JSON.stringify(child.native) !== JSON.stringify(original.native)) throw refuseDevV1("invalid","birth.same-original-native-gateway-resources-required");
    for (const launch of child.launches) launches.set(JSON.stringify(launch), launch);
  }
  return Object.freeze({ ...original, launches: Object.freeze([...launches.values()]) });
}

/** 🎟️ Declares only the exact retained CAD child derived from its issued parent request. */
export function rootDevPlaygroundChildCapabilitiesV1(capabilities:NativeBuildCallerCapabilitiesV1,argv:readonly string[]):NativeBuildCallerCapabilitiesV1{
 const child=rootDevPlaygroundPreparedChildV1(argv);
 if(!child)return capabilities;
 const original=JSON.stringify(["repo",...argv]);
 if(JSON.stringify(capabilities.arguments)!==original||!capabilities.launches.some(launch=>JSON.stringify(launch)===original))throw Error("Exact original playground launch required");
 return Object.freeze({...capabilities,launches:Object.freeze([...capabilities.launches,Object.freeze(["repo",...child])])});
}

/** 🌱️ Declares exactly the root playground request as Native caller DATA without planning a build graph. */
export async function rootDevPlaygroundFreshCapabilitiesV1(root: string, argv: readonly string[], environment: NodeJS.ProcessEnv): Promise<Readonly<Record<string, unknown>> | null> {
  const request = rootDevPlaygroundRequestV1(argv);
  if (!request) return null;
  if (environment.SEMIO_BUILD_MODE !== undefined && environment.SEMIO_BUILD_MODE !== request.profile) {
    throw refuseDevV1("invalid","birth.playground-profile-disagrees-with-the-requested-build");
  }
  const [{ createNativeBuildCallerCapabilitiesV1 }, { parseBuildInvocationV1 }] = await Promise.all([
    import("../../../🏗️build/📥️caller/🟦️.ts"),
    import("../../../🏗️build/🧭️invocation/🟦️.ts"),
  ]);
  const { tool } = parseBuildInvocationV1([], environment);
  const capabilities = rootDevPlaygroundChildCapabilitiesV1(createNativeBuildCallerCapabilitiesV1(root, argv, tool, { ...environment, SEMIO_BUILD_MODE: request.profile }), argv);
  const { generatedScanPortsV1 } = await import("../📡️scan-feed/🟦️.ts");
  const ports = generatedScanPortsV1(root);
  let generated: readonly (readonly string[])[];
  if (request.renderer === "react" && !request.sourceCut) {
    const { reactPlaygroundGeneratedArgumentsV1 } = await import("../🎮️playground/🟦️.ts");
    generated = await reactPlaygroundGeneratedArgumentsV1(root, request.variant, environment.SEMIO_PLUGIN_CATALOG, ports);
  } else {
    const { generatedPrerequisiteArgumentsV1 } = await import("../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🏭️generated-owner/🟦️.ts");
    generated = await generatedPrerequisiteArgumentsV1(root, ports);
  }
  const launches = [...capabilities.launches, ...generated.map(child => ["repo", ...child])];
  return Object.freeze({ ...capabilities, launches });
}

/** 🌐️ Admits the Hub owner's exact default or selected-package request. */
export function rootDevHubRequestV1(argv: readonly string[]): Readonly<{url?: string; packages?: string; sourceCut?: true; sourceCutDigest?: string}> | null {
  const {prefix, packagesFlag, sourceCutFlag} = schema.$defs.HubProtocol.const;
  if (!prefix.every((word, index) => argv[index] === word)) return null;
  const args = argv.slice(prefix.length);
  const cut = args.at(-1), sourceCut = cut === sourceCutFlag || cut?.startsWith(sourceCutFlag+"=");
  const sourceCutDigest = sourceCut && cut !== sourceCutFlag ? cut!.slice(sourceCutFlag.length+1) : undefined;
  if(sourceCut)args.pop();
  let url: string | undefined, packages: string | undefined;
  if (args[0] !== undefined && args[0] !== packagesFlag) url = args.shift();
  if (args.length) {
    if (args.length !== 2 || args[0] !== packagesFlag) return null;
    packages = args[1];
  }
  const request = {...url === undefined ? {} : {url}, ...packages === undefined ? {} : {packages}, ...sourceCut ? {sourceCut:true as const} : {}, ...sourceCutDigest === undefined ? {} : {sourceCutDigest}};
  if(sourceCut&&(!url||!/^http:\/\/127\.0\.0\.1:[1-9][0-9]{0,4}\/?$/u.test(url)))return null;
  if (validateJsonSchemaSubset(schema.$defs.HubRequest, request).length) return null;
  if (url !== undefined) try { new URL(url); } catch { return null; }
  return Object.freeze(request);
}

/** 🎟️ Issues only the original release-mode native Hub request without graph planning. */
export async function rootDevHubFreshCapabilitiesV1(root: string, argv: readonly string[], environment: NodeJS.ProcessEnv): Promise<NativeBuildCallerCapabilitiesV1 | null> {
  if (!rootDevHubRequestV1(argv)) return null;
  const profile = schema.$defs.HubProtocol.const.profile;
  if (environment.SEMIO_BUILD_MODE !== undefined && environment.SEMIO_BUILD_MODE !== profile) throw refuseDevV1("invalid","birth.hub-profile-disagrees-with-the-requested-build");
  const [{createNativeBuildCallerCapabilitiesV1, readBuildAuthoringCapabilitiesV1}, {parseBuildInvocationV1}] = await Promise.all([
    import("../../../🏗️build/📥️caller/🟦️.ts"),
    import("../../../🏗️build/🧭️invocation/🟦️.ts"),
  ]);
  const effective = {...environment, SEMIO_BUILD_MODE: profile};
  const {tool} = parseBuildInvocationV1([], effective);
  const capabilities = environment.SEMIO_SCRIPT_CAPABILITIES === undefined
    ? createNativeBuildCallerCapabilitiesV1(root, argv, tool, effective)
    : readBuildAuthoringCapabilitiesV1(root, argv, tool, JSON.parse(environment.SEMIO_SCRIPT_CAPABILITIES));
  if (capabilities.buildMode !== profile) throw refuseDevV1("failed","birth.original-authored-hub-build-mode-changed");
  return capabilities;
}

/** ⏳️ Issues native build authority only for the original time-travel request. */
export async function rootDevTimeTravelFreshCapabilitiesV1(root: string, argv: readonly string[], environment: NodeJS.ProcessEnv): Promise<NativeBuildCallerCapabilitiesV1 | null> {
  const protocol = schema.$defs.TimeTravelProtocol.const;
  if (!protocol.prefix.every((word, index) => argv[index] === word)) return null;
  const effective = {...environment, SEMIO_BUILD_MODE: readBuildMode(environment.SEMIO_BUILD_MODE ?? protocol.profile)};
  const [{createNativeBuildCallerCapabilitiesV1, readBuildAuthoringCapabilitiesV1}, {parseBuildInvocationV1}] = await Promise.all([
    import("../../../🏗️build/📥️caller/🟦️.ts"),
    import("../../../🏗️build/🧭️invocation/🟦️.ts"),
  ]);
  const {tool} = parseBuildInvocationV1([], effective);
  return environment.SEMIO_SCRIPT_CAPABILITIES === undefined
    ? createNativeBuildCallerCapabilitiesV1(root, argv, tool, effective)
    : readBuildAuthoringCapabilitiesV1(root, argv, tool, JSON.parse(environment.SEMIO_SCRIPT_CAPABILITIES));
}
