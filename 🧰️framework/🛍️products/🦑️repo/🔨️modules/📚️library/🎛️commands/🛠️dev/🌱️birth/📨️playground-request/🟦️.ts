import schema from "../🧬️schema/🔣️.json" with { type: "json" };
import { validateJsonSchemaSubset } from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {sourceCutOptionV1} from "../📸️cut-flag/🟦️.ts";
import placementSchema from "../../../../⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/📍️placement/🧬️schema/🔣️.json" with { type: "json" };

export type PlaygroundServeRequestV1 = Readonly<{ variant: string; renderer: "react" | "wgpu" | "native"; profile: "prototype" | "release"; publishedEmitter?: string; sourceCut?: true; sourceCutComponent?: keyof typeof schema.$defs.PlaygroundProtocol.const.sourceCutScopes; sourceCutDigest?:string; freshLane?: true; serveExisting?: true; rendererSourceCutDigest?: string; sourceSnapshotDigest?: string; compilerPlacement?: "repository"; drawAuthoredRaster?: true; signedLayoutFixture?: true; nativeApp?: "s.draw.drawing@1/*#editor" | "s.draw.drawing@1/*#viewer" }>;

/** ⏳️ Independently admitted live browser stages finish before the root books its own reservation. */
export function playgroundDefersRootCapacityV1(request:PlaygroundServeRequestV1|null):boolean {
  return request !== null && (request.renderer === "react" || request.renderer === "wgpu")
    && !request.sourceCut && !request.serveExisting && request.rendererSourceCutDigest === undefined;
}


/** 🎮️ Admits only the complete root request for the playground owner. It stays free of the playground owner's modules so a provider closure that names the request reaches no generated output.
 * @see ../🧬️schema/🔣️.json */
export function rootDevPlaygroundRequestV1(argv: readonly string[]): PlaygroundServeRequestV1 | null {
  const { prefix, operands, publishedEmitterFlag, sourceCutFlag, freshLaneFlag, serveExistingFlag, rendererSourceCutFlag, sourceSnapshotFlag, drawAuthoredRasterFlag, nativeAppFlag } = schema.$defs.PlaygroundProtocol.const;
  const placementFlag = placementSchema.definitions.Protocol.const.flag;
  if (!prefix.every((word, index) => argv[index] === word) || argv.length < operands) return null;
  const [, , variant, renderer, profile] = argv;
  let publishedEmitter: string | undefined, sourceCut = false, sourceCutComponent: PlaygroundServeRequestV1["sourceCutComponent"], sourceCutDigest:string|undefined, freshLane = false, serveExisting = false, rendererSourceCutDigest: string | undefined, drawAuthoredRaster = false, signedLayoutFixture = false, nativeApp: string | undefined;
  let sourceSnapshotDigest: string | undefined, compilerPlacement: "repository" | undefined;
  for (let index = operands; index < argv.length; index++) {
    const flag = argv[index]!;
    if (flag === schema.$defs.SignedLayoutFixtureProtocol.const.fixtureFlag && !signedLayoutFixture) signedLayoutFixture = true;
    else if (flag === freshLaneFlag && !freshLane) freshLane = true;
    else if (flag === serveExistingFlag && !serveExisting) serveExisting = true;
    else if (flag.startsWith(rendererSourceCutFlag + "=") && rendererSourceCutDigest === undefined) rendererSourceCutDigest = flag.slice(rendererSourceCutFlag.length + 1);
    else if (flag.startsWith(sourceSnapshotFlag + "=") && sourceSnapshotDigest === undefined) sourceSnapshotDigest = flag.slice(sourceSnapshotFlag.length + 1);
    else if (flag === placementFlag && compilerPlacement === undefined) compilerPlacement = "repository";
    else if (flag === drawAuthoredRasterFlag && !drawAuthoredRaster) drawAuthoredRaster = true;
    else if (flag === nativeAppFlag && nativeApp === undefined && argv[index + 1] !== undefined) nativeApp = argv[++index];
    else if (flag === publishedEmitterFlag && publishedEmitter === undefined && argv[index + 1] !== undefined) publishedEmitter = argv[++index];
    else if (index === argv.length - 1 && sourceCutOptionV1(flag)) {
      sourceCut = true;
      if(flag!==sourceCutFlag){
        const value=flag.slice(sourceCutFlag.length+1),[scope,digest]=value.split("@");
        if(scope && Object.hasOwn(schema.$defs.PlaygroundProtocol.const.sourceCutScopes,scope)){sourceCutComponent=scope as PlaygroundServeRequestV1["sourceCutComponent"];sourceCutDigest=digest;}
        else sourceCutDigest=value;
      }
    }
    else return null;
  }
  if (sourceCut && freshLane) return null;
  const request = { variant, renderer, profile, ...(publishedEmitter === undefined ? {} : { publishedEmitter }), ...(sourceCut ? { sourceCut: true } : {}), ...(sourceCutComponent ? { sourceCutComponent } : {}), ...(sourceCutDigest ? { sourceCutDigest } : {}), ...(signedLayoutFixture ? { signedLayoutFixture: true } : {}), ...(freshLane ? { freshLane: true } : {}), ...(serveExisting ? { serveExisting: true } : {}), ...(rendererSourceCutDigest === undefined ? {} : { rendererSourceCutDigest }), ...(sourceSnapshotDigest === undefined ? {} : { sourceSnapshotDigest }), ...(compilerPlacement === undefined ? {} : { compilerPlacement }), ...(drawAuthoredRaster ? { drawAuthoredRaster: true } : {}), ...(nativeApp === undefined ? {} : { nativeApp }) };
  if (validateJsonSchemaSubset(schema.$defs.PlaygroundRequest, request).length) return null;
  return Object.freeze(request as PlaygroundServeRequestV1);
}

/** 📬️ Returns the held child argv without the parent-verified emitter pin, or undefined for other requests.
 * @see ../🧬️schema/🔣️.json */
export function rootDevPlaygroundPreparedChildV1(argv: readonly string[]): readonly string[] | undefined {
  const request = rootDevPlaygroundRequestV1(argv);
  if (request === null || !["bim","cad","stdio-pdf-1-7"].includes(request.variant) || request.sourceCutDigest === undefined || request.publishedEmitter === undefined) return undefined;
  const { publishedEmitterFlag } = schema.$defs.PlaygroundProtocol.const, at = argv.indexOf(publishedEmitterFlag);
  return Object.freeze([...argv.slice(0, at), ...argv.slice(at + 2)]);
}

/** 🖼️ The exact release request the issued signed Layout fixture child is declared under: the owned launcher's own selection.
 * @see ../🧬️schema/🔣️.json */
export function signedLayoutFixtureChildArgumentsV1(): readonly string[] {
  const { prefix, sourceCutFlag } = schema.$defs.PlaygroundProtocol.const, { variant, renderer, profile, fixtureFlag } = schema.$defs.SignedLayoutFixtureProtocol.const;
  return Object.freeze([...prefix, variant, renderer, profile, fixtureFlag, sourceCutFlag]);
}

/** 🎮️ Projects a validated native request onto the native entrypoint argument contract. */
export function nativePlaygroundRunArgumentsV1(request:PlaygroundServeRequestV1):string[]{
  const {drawAuthoredRasterFlag,nativeAppFlag}=schema.$defs.PlaygroundProtocol.const;
  return [request.variant,request.profile,...(request.drawAuthoredRaster?[drawAuthoredRasterFlag]:[]),...(request.nativeApp?[nativeAppFlag,request.nativeApp]:[])];
}
