import schema from "./🧬️schema/🔣️.json" with { type: "json" };
import mcpRequestSchema from "./📨️mcp/🔣️.json" with { type: "json" };
import registry from "../../🗂️registry/🔣️.json" with { type: "json" };
import type { NativeBuildCallerCapabilitiesV1 } from "../../../🏗️build/📥️caller/📋️contract/🟦️.ts";
import { validateJsonSchemaSubset } from "../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import { MCP_BINARY_TARGET, MCP_STDIO_BUILD_MODE_V1, mcpStagingTargetV1 } from "../../../../../../💻️os/🔨️modules/🌉️mcp/📦️binary/🎯️staging/🟦️.ts";
import { readBuildMode, type BuildMode } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎚️mode/🟦️.ts";
import stagingSchema from "../../../../../../💻️os/🔨️modules/🌉️mcp/📡️stdio/🏗️staging/🧬️schema/🔣️.json" with { type: "json" };
import { rootDevHubRequestV1 } from "./🌐️hub-request/🟦️.ts";
import { rootDevPlaygroundPreparedChildV1, rootDevPlaygroundRequestV1 } from "./📨️playground-request/🟦️.ts";
import { refuseDevV1 } from "../📖️texts/🟦️.ts";
import { isAbsolute, relative, resolve, sep } from "node:path";
import { readFileSync } from "node:fs";

const protocol = schema.$defs.Protocol.const;
const generatedOwners = stagingSchema.definitions.Producer.const.prerequisites.map(row => Object.freeze(["run", row.target, protocol.outputFlag]));
type ProcessMatrixProtocolV1=Readonly<{prefix:readonly string[];sourceCaptureReserveMegabytes:number;sourceDigestFlag:string;workerReadinessFlag:string;captureCutFlag:string;artifactPath:readonly string[];profile:string;packages:string;browser:readonly string[]}>;
const matrixDefinitions=schema.$defs as Record<string,unknown>;
const matrixRoute=registry.commands.find(command=>command.id==="dev")?.routes?.find(route=>route.segments.length===1&&route.segments[0]==="process-matrix");
const isMatrixRouteV1=(argv:readonly string[]):boolean=>matrixRoute!==undefined&&argv[0]==="dev"&&matrixRoute.segments.every((segment,index)=>argv[index+1]===segment);
/** 🧬️ Reads the complete Process Matrix declaration only for its registered route. */
function requireProcessMatrixProtocolV1():ProcessMatrixProtocolV1{
 const value=(matrixDefinitions.ProcessMatrixProtocol as {const?:unknown}|undefined)?.const,request=matrixDefinitions.ProcessMatrixRequest;
 if(!value||typeof value!=="object"||!request||typeof request!=="object")throw refuseDevV1("invalid","matrix.protocol-incomplete");
 const row=value as ProcessMatrixProtocolV1;
 if(!Array.isArray(row.prefix)||row.prefix.length!==2||row.prefix[0]!=="dev"||row.prefix[1]!==matrixRoute?.segments[0]||!Number.isSafeInteger(row.sourceCaptureReserveMegabytes)||row.sourceCaptureReserveMegabytes<1||typeof row.sourceDigestFlag!=="string"||typeof row.workerReadinessFlag!=="string"||typeof row.captureCutFlag!=="string"||!Array.isArray(row.artifactPath)||!row.artifactPath.every(part=>typeof part==="string")||row.profile!=="release"||typeof row.packages!=="string"||!Array.isArray(row.browser)||!row.browser.every(part=>typeof part==="string"))throw refuseDevV1("invalid","matrix.protocol-incomplete");
 return row;
}

/** 🌡️ Books source inspection and capture above the ordinary command reservation. */
export function processMatrixSourceReserveMegabytesV1(argv:readonly string[]):number|undefined{
  if(!isMatrixRouteV1(argv))return;
  const {prefix,sourceCaptureReserveMegabytes,sourceDigestFlag,captureCutFlag}=requireProcessMatrixProtocolV1();
  if(!prefix.every((word,index)=>argv[index]===word))return;
  if(argv.length===prefix.length)return sourceCaptureReserveMegabytes;
  if(argv.length!==prefix.length+1)return;
  const option=argv.at(-1)!,capturePrefix=captureCutFlag+"=";
  if(option===sourceDigestFlag||option.startsWith(capturePrefix)&&/^[a-f0-9]{64}$/u.test(option.slice(capturePrefix.length)))return sourceCaptureReserveMegabytes;
}

/** 📥️ Routes Process source options after root capacity admission. */
export async function runProcessMatrixSourceArgumentsV1(workspace:string,argv:readonly string[],environment:NodeJS.ProcessEnv,capacityEnvironment:Readonly<Record<string,string>>,run:(selected:readonly string[])=>Promise<void>):Promise<void>{
  requireProcessMatrixProtocolV1();
  const {isProcessMatrixSourceDigestV1,isProcessMatrixWorkerReadinessV1,publishProcessMatrixWorkerReadinessCommandV1,readProcessMatrixSourceDigestV1,withFreshProcessMatrixArgumentsV1}=await import("../📸️matrix-source/🟦️.ts");
  try{
    if(isProcessMatrixSourceDigestV1(argv)){console.log(await readProcessMatrixSourceDigestV1(workspace,environment,capacityEnvironment));return;}
    if(isProcessMatrixWorkerReadinessV1(argv))return await publishProcessMatrixWorkerReadinessCommandV1(workspace,environment,capacityEnvironment);
    return await withFreshProcessMatrixArgumentsV1(workspace,argv,environment,run,capacityEnvironment);
  }catch(error){
    const [{isRepoErrorV1,renderRepoErrorV1,repoErrorExitCodeV1},{resolveHostCapacityLanguageV1}]=await Promise.all([
      import("../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/🚨️error/🟦️.ts"),
      import("../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🌡️host-capacity/🟦️.ts"),
    ]);
    if(!isRepoErrorV1(error)||!error.key.startsWith("dev.matrix.")&&error.key!=="process.build.exact-checkout-generation-required")throw error;
    process.stderr.write(renderRepoErrorV1(error,resolveHostCapacityLanguageV1(environment))+"\n");
    process.exitCode=repoErrorExitCodeV1(error.code);
  }
}

/** 🧪️ Recognizes only one exact retained source digest for the Process matrix. */
export function rootDevProcessMatrixRequestV1(argv: readonly string[]): Readonly<{sourceCutDigest:string}> | null {
  if(!isMatrixRouteV1(argv))return null;
  const {prefix}=requireProcessMatrixProtocolV1(), flag=schema.$defs.HubProtocol.const.sourceCutFlag+"=";
  if(argv.length!==prefix.length+1||!prefix.every((word,index)=>word===argv[index])||!argv[prefix.length]!.startsWith(flag))return null;
  const request={sourceCutDigest:argv[prefix.length]!.slice(flag.length)};
  return validateJsonSchemaSubset(matrixDefinitions.ProcessMatrixRequest,request).length?null:Object.freeze(request);
}

/** 📂️ Locates Process acceptance reports independently of native compiler artifacts. */
export function rootDevProcessMatrixArtifactDirectoryV1(workspace:string):string {
  return resolve(workspace,...requireProcessMatrixProtocolV1().artifactPath);
}

type ProcessMatrixCapabilitiesV1=NativeBuildCallerCapabilitiesV1&Readonly<{artifacts?:string}>;

/** 🧾️ Reads the one Hub endpoint and dedicated output directory from the matrix's exact declaration. */
export function rootDevProcessMatrixLaunchV1(workspace:string,argv:readonly string[],original:ProcessMatrixCapabilitiesV1):Readonly<{digest:string;hubArgs:string[];artifactDirectory:string}>{
  const request=rootDevProcessMatrixRequestV1(argv),artifactDirectory=rootDevProcessMatrixArtifactDirectoryV1(workspace),processMatrixProtocol=requireProcessMatrixProtocolV1();
  const [selected,hub,browser]=original.launches;
  const wanted=["repo",...argv],equal=(a:unknown,b:unknown)=>JSON.stringify(a)===JSON.stringify(b);
  const hubArgs=hub?.slice(3)??[],parsed=rootDevHubRequestV1(["dev","hub",...hubArgs]);
  if(!request||original.buildMode!==processMatrixProtocol.profile||original.artifacts!==artifactDirectory||
    original.launches.length!==3||!equal(original.arguments,wanted)||!equal(original.selection,wanted)||!equal(selected,wanted)||
    !parsed?.url||parsed.url!==new URL(parsed.url).origin||parsed.packages!==processMatrixProtocol.packages||parsed.sourceCutDigest!==request.sourceCutDigest||
    !equal(hub,["repo","dev","hub",parsed.url,schema.$defs.HubProtocol.const.packagesFlag,processMatrixProtocol.packages,argv.at(-1)])||
    !equal(browser,[...processMatrixProtocol.browser,argv.at(-1)]))throw Error("Exact retained Process matrix launch required");
  return Object.freeze({digest:request.sourceCutDigest,hubArgs,artifactDirectory});
}

/** 🌱️ Issues only the matrix, its fixed-package Hub and the owned React browser serve. */
export async function rootDevProcessMatrixFreshCapabilitiesV1(root:string,argv:readonly string[],environment:NodeJS.ProcessEnv):Promise<ProcessMatrixCapabilitiesV1|null>{
  const request=rootDevProcessMatrixRequestV1(argv);
  if(!request)return null;
  const processMatrixProtocol=requireProcessMatrixProtocolV1(),profile=processMatrixProtocol.profile as "release";
  if(environment.SEMIO_BUILD_MODE!==undefined&&environment.SEMIO_BUILD_MODE!==profile)throw Error("Process matrix requires the release build mode");
  const [{createNativeBuildCallerCapabilitiesV1,readBuildAuthoringCapabilitiesV1},{parseBuildInvocationV1}]=await Promise.all([
    import("../../../🏗️build/📥️caller/🟦️.ts"),
    import("../../../🏗️build/🧭️invocation/🟦️.ts"),
  ]);
  const effective={...environment,SEMIO_BUILD_MODE:profile},{tool}=parseBuildInvocationV1([],effective);
  if(environment.SEMIO_SCRIPT_CAPABILITIES!==undefined){
    const authored=Object.freeze({...readBuildAuthoringCapabilitiesV1(root,argv,tool,JSON.parse(environment.SEMIO_SCRIPT_CAPABILITIES),effective),artifacts:rootDevProcessMatrixArtifactDirectoryV1(root)});
    rootDevProcessMatrixLaunchV1(root,argv,authored);
    return authored;
  }
  const original=createNativeBuildCallerCapabilitiesV1(root,argv,tool,effective);
  const {freeLoopbackPort}=await import("../../../../../../../../🌎️hub/🚀️local-bootstrap/🏃️execution/🟦️.ts");
  const origin="http://127.0.0.1:"+await freeLoopbackPort();
  const hub=Object.freeze(["repo","dev","hub",origin,schema.$defs.HubProtocol.const.packagesFlag,processMatrixProtocol.packages,argv.at(-1)!]);
  const issued=Object.freeze({...original,artifacts:rootDevProcessMatrixArtifactDirectoryV1(root),launches:Object.freeze([...original.launches,hub,Object.freeze([...processMatrixProtocol.browser,argv.at(-1)!])])});
  rootDevProcessMatrixLaunchV1(root,argv,issued);
  return issued;
}

/** 🧭️ The launcher's build mode for an environment: exactly what `servePublishedMcpStdioV1` derives from the issued invocation. */
export const rootDevMcpBuildModeV1 = (environment: Readonly<Record<string, string | undefined>>): BuildMode => readBuildMode(environment.SEMIO_BUILD_MODE ?? MCP_STDIO_BUILD_MODE_V1);

/** 🎯️ Recognizes only the finite workspace MCP publication request. */
export const rootDevMcpBuildRequestV1 = (argv: readonly string[]): boolean => validateJsonSchemaSubset(mcpRequestSchema.$defs.McpBuildRequest, argv).length === 0;

/** 🎯️ Recognizes the exact finite MCP model request. */
export const rootDevMcpModelBuildRequestV1 = (argv: readonly string[]): string | null => {
  const prefix = mcpRequestSchema.$defs.McpModelBuildProtocol.const.prefix;
  if (argv.length !== prefix.length + 1 && argv.length !== prefix.length + 3 || !prefix.every((word,index)=>argv[index]===word)) return null;
  const pluginId=argv[prefix.length]!, held=argv.length===prefix.length+3;
  if(held && argv[prefix.length+1]!==mcpRequestSchema.$defs.McpModelBuildProtocol.const.sourceDigestFlag)return null;
  const request=held?{pluginId,sourceDigest:argv[prefix.length+2]}:{pluginId};
  return validateJsonSchemaSubset(mcpRequestSchema.$defs.McpModelBuildRequest,request).length ? null : pluginId;
};

/** 📸️ Reads the exact retained source digest only from a valid finite model request. */
export const rootDevMcpModelSourceDigestV1 = (argv:readonly string[]):string|null => rootDevMcpModelBuildRequestV1(argv)!==null && argv.length===mcpRequestSchema.$defs.McpModelBuildProtocol.const.prefix.length+3 ? argv.at(-1)! : null;

/** 📚️ Reads the selected catalog and target from the canonical workspace MCP declaration. */
export function rootDevMcpModelConfigurationV1(root:string):Readonly<{catalog:string;catalogTarget:string}>{
  const workspace=resolve(root),config=JSON.parse(readFileSync(resolve(workspace,".mcp.json"),"utf8"))?.mcpServers?.semio;
  const args=config?.args;
  if(config?.type!=="stdio"||config.command!=="repo"||!Array.isArray(args)||!args.every((value:unknown)=>typeof value==="string")||!protocol.prefix.every((word,index)=>args[index]===word))throw Error("Exact configured semio MCP required");
  const value=(flag:string)=>{const at=args.indexOf(flag);if(at<protocol.prefix.length||args.indexOf(flag,at+1)!==-1||typeof args[at+1]!=="string"||args[at+1].startsWith("--"))throw Error("Exact configured MCP catalog required");return args[at+1] as string;};
  const path=value("--catalog"),catalogTarget=value(protocol.catalogFlag),catalog=resolve(workspace,path),within=relative(workspace,catalog);
  if(isAbsolute(path)||!within||within===".."||within.startsWith(".."+sep)||isAbsolute(within)||validateJsonSchemaSubset(schema.$defs.Target,catalogTarget).length)throw Error("Workspace MCP catalog and declared target required");
  return Object.freeze({catalog,catalogTarget});
}

/** 🌱️ Declares only the native gateway and explicit catalog descendants of the canonical OS MCP launch, mode-suffixed exactly as the launcher stages them. */
export function rootDevMcpBuildRequestsV1(argv: readonly string[], mode: BuildMode): readonly (readonly string[])[] | null {
  const build = rootDevMcpBuildRequestV1(argv) || rootDevMcpModelBuildRequestV1(argv)!==null;
  if (!build && (!protocol.prefix.every((word, index) => argv[index] === word) || argv.some(word => protocol.helpFlags.includes(word)))) return null;
  const targets = [MCP_BINARY_TARGET], at = build ? -1 : argv.indexOf(protocol.catalogFlag, protocol.prefix.length);
  if (at >= 0) {
    const target = argv[at + 1];
    if (argv.indexOf(protocol.catalogFlag, at + 1) >= 0 || validateJsonSchemaSubset(schema.$defs.Target, target).length) throw refuseDevV1("failed","birth.catalog-target-requires-one-declared-build-target");
    targets.push(target!);
  }
  return Object.freeze([...new Set(targets)].map(target => Object.freeze(["run", mcpStagingTargetV1(target, mode), protocol.outputFlag])));
}

/** 🎟️ Issues native resource DATA and exact descendant declarations before the canonical dev invocation is born. */
export async function rootDevMcpFreshCapabilitiesV1(root: string, argv: readonly string[], environment: Record<string, string | undefined>): Promise<Readonly<Record<string, unknown>> | null> {
  const mode = rootDevMcpBuildModeV1(environment), requests = rootDevMcpBuildRequestsV1(argv, mode), pluginId=rootDevMcpModelBuildRequestV1(argv);
  if (!requests) return null;
  const { issueRepositoryScriptProvidersV1 } = await import("../../../🏃️process/🔌️providers/🟦️.ts");
  const { createBuildBootstrapCapabilitiesV1 } = await import("../../../🏗️build/📥️caller/📤️child/🟦️.ts");
  const { createNativeBuildCallerCapabilitiesV1 } = await import("../../../🏗️build/📥️caller/🟦️.ts");
  issueRepositoryScriptProvidersV1(environment);
  const configured=pluginId===null?undefined:rootDevMcpModelConfigurationV1(root);
  const targets=configured?[...requests,["run",mcpStagingTargetV1(configured.catalogTarget,mode),protocol.outputFlag]]:requests;
  const descendants = await Promise.all(targets.map(request => createBuildBootstrapCapabilitiesV1(root, request, environment)));
  const first = descendants[0]!, original = createNativeBuildCallerCapabilitiesV1(root, argv, first.tool, { ...environment, SEMIO_BUILD_MODE: first.buildMode });
  const launches = new Map(original.launches.map(launch => [JSON.stringify(launch), launch]));
  for (const request of generatedOwners) launches.set(JSON.stringify(["repo", ...request]), ["repo", ...request]);
  if(configured&&pluginId){
    const {runPlaygroundStageV1}=await import("../🎮️playground/🧱️stages/🟦️.ts");
    const {generated}=await runPlaygroundStageV1(root,"generated",{variant:pluginId,scan:"all",configured:configured.catalog},{environment:{...environment,SEMIO_PLUGIN_CATALOG:configured.catalog}});
    for(const request of generated) launches.set(JSON.stringify(["repo",...request]),["repo",...request]);
  }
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
export async function rootDevPlaygroundFreshCapabilitiesV1(root: string, argv: readonly string[], environment: NodeJS.ProcessEnv): Promise<NativeBuildCallerCapabilitiesV1 | null> {
  const request = rootDevPlaygroundRequestV1(argv);
  if (!request) return null;
  if (environment.SEMIO_BUILD_MODE !== undefined && environment.SEMIO_BUILD_MODE !== request.profile) {
    throw refuseDevV1("invalid","birth.playground-profile-disagrees-with-the-requested-build");
  }
  const [{ createNativeBuildCallerCapabilitiesV1, readBuildAuthoringCapabilitiesV1 }, { parseBuildInvocationV1 }] = await Promise.all([
    import("../../../🏗️build/📥️caller/🟦️.ts"),
    import("../../../🏗️build/🧭️invocation/🟦️.ts"),
  ]);
  const { tool } = parseBuildInvocationV1([], environment);
  const effective = { ...environment, SEMIO_BUILD_MODE: request.profile };
  const original = environment.SEMIO_SCRIPT_CAPABILITIES === undefined
    ? createNativeBuildCallerCapabilitiesV1(root, argv, tool, effective)
    : readBuildAuthoringCapabilitiesV1(root, argv, tool, JSON.parse(environment.SEMIO_SCRIPT_CAPABILITIES), effective);
  if (original.buildMode !== request.profile) throw refuseDevV1("invalid", "birth.playground-profile-disagrees-with-the-requested-build");
  const capabilities = rootDevPlaygroundChildCapabilitiesV1(original, argv);
  if (request.serveExisting || request.sourceCutDigest || request.rendererSourceCutDigest) return capabilities;
  const { runPlaygroundStageV1 } = await import("../🎮️playground/🧱️stages/🟦️.ts");
  const { generated } = await runPlaygroundStageV1(root, "generated", { variant: request.variant, scan: request.renderer === "react" && !request.sourceCut ? "react" : "all", ...environment.SEMIO_PLUGIN_CATALOG === undefined ? {} : { configured: environment.SEMIO_PLUGIN_CATALOG } }, { environment });
  const react = request.renderer === "react" && request.sourceCut ? (await runPlaygroundStageV1(root, "generated", { variant: request.variant, scan: "react", ...environment.SEMIO_PLUGIN_CATALOG === undefined ? {} : { configured: environment.SEMIO_PLUGIN_CATALOG } }, { environment })).generated : [];
  const children = [...new Map([...generated,...react].map(child => [JSON.stringify(child),child])).values()];
  const launches = [...capabilities.launches, ...children.map(child => ["repo", ...child])];
  return Object.freeze({ ...capabilities, launches });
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

/** 🌐️ Issues native authority for exact graph-independent browser producer requests. */
export async function rootDevBrowserFreshCapabilitiesV1(root:string,argv:readonly string[],environment:NodeJS.ProcessEnv):Promise<NativeBuildCallerCapabilitiesV1|null>{
  if(argv[0]!=="dev")return null;
  const route=argv[1],mode=route==="browser-assets"&&argv.length===3?argv[2]:route==="browser-build"&&argv.length===4&&/^[a-z0-9]+(?:-[a-z0-9]+)*$/u.test(argv[2]!)?argv[3]:undefined;
  const tools=route==="browser-tools"&&validateJsonSchemaSubset((await import("../🌐️browser-tools/🧬️schema/🔣️.json",{with:{type:"json"}})).default,argv.slice(2)).length===0;
  if(!tools&&mode!=="prototype"&&mode!=="release")return null;
  const profile=tools?readBuildMode(environment.SEMIO_BUILD_MODE??"prototype"):readBuildMode(mode);
  if(environment.SEMIO_BUILD_MODE!==undefined&&environment.SEMIO_BUILD_MODE!==profile)throw Error("Browser request profile disagrees with the requested build mode");
  const [{createNativeBuildCallerCapabilitiesV1,readBuildAuthoringCapabilitiesV1},{parseBuildInvocationV1}]=await Promise.all([
    import("../../../🏗️build/📥️caller/🟦️.ts"),import("../../../🏗️build/🧭️invocation/🟦️.ts"),
  ]);
  const effective={...environment,SEMIO_BUILD_MODE:profile},{tool}=parseBuildInvocationV1([],effective);
  const original=environment.SEMIO_SCRIPT_CAPABILITIES===undefined?createNativeBuildCallerCapabilitiesV1(root,argv,tool,effective):readBuildAuthoringCapabilitiesV1(root,argv,tool,JSON.parse(environment.SEMIO_SCRIPT_CAPABILITIES),effective);
  if(original.buildMode!==profile)throw Error("Browser request profile disagrees with the Original build mode");
  return original;
}
