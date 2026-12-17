import schema from "../🧬️schema/🔣️.json" with { type: "json" };
import { validateJsonSchemaSubset } from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {sourceCutOptionV1} from "../📸️cut-flag/🟦️.ts";

export type PlaygroundServeRequestV1 = Readonly<{ variant: string; renderer: "react" | "wgpu" | "native"; profile: "prototype" | "release"; publishedEmitter?: string; sourceCut?: true; sourceCutComponent?: "gis" | "norm"; sourceCutDigest?:string; freshLane?: true; serveExisting?: true }>;

/** 🎮️ Admits only the complete root request for the playground owner. It stays free of the playground owner's modules so a provider closure that names the request reaches no generated output.
 * @see ../🧬️schema/🔣️.json */
export function rootDevPlaygroundRequestV1(argv: readonly string[]): PlaygroundServeRequestV1 | null {
  const { prefix, operands, publishedEmitterFlag, sourceCutFlag, freshLaneFlag, serveExistingFlag } = schema.$defs.PlaygroundProtocol.const;
  if (!prefix.every((word, index) => argv[index] === word) || argv.length < operands) return null;
  const [, , variant, renderer, profile] = argv;
  let publishedEmitter: string | undefined, sourceCut = false, sourceCutComponent: "gis" | "norm" | undefined, sourceCutDigest:string|undefined, freshLane = false, serveExisting = false;
  for (let index = operands; index < argv.length; index++) {
    const flag = argv[index]!;
    if (flag === freshLaneFlag && !freshLane) freshLane = true;
    else if (flag === serveExistingFlag && !serveExisting) serveExisting = true;
    else if (flag === publishedEmitterFlag && publishedEmitter === undefined && argv[index + 1] !== undefined) publishedEmitter = argv[++index];
    else if (index === argv.length - 1 && sourceCutOptionV1(flag)) {
      sourceCut = true;
      if(flag!==sourceCutFlag){
        const value=flag.slice(sourceCutFlag.length+1),[scope,digest]=value.split("@");
        if(scope==="gis"||scope==="norm"){sourceCutComponent=scope;sourceCutDigest=digest;}
        else sourceCutDigest=value;
      }
    }
    else return null;
  }
  if (sourceCut && freshLane) return null;
  const request = { variant, renderer, profile, ...(publishedEmitter === undefined ? {} : { publishedEmitter }), ...(sourceCut ? { sourceCut: true } : {}), ...(sourceCutComponent ? { sourceCutComponent } : {}), ...(sourceCutDigest ? { sourceCutDigest } : {}), ...(freshLane ? { freshLane: true } : {}), ...(serveExisting ? { serveExisting: true } : {}) };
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
