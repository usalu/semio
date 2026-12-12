import schema from "../🧬️schema/🔣️.json" with { type: "json" };
import { validateJsonSchemaSubset } from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {sourceCutOptionV1} from "../📸️cut-flag/🟦️.ts";

export type PlaygroundServeRequestV1 = Readonly<{ variant: string; renderer: "react" | "wgpu" | "native"; profile: "prototype" | "release"; publishedEmitter?: string; sourceCut?: true; sourceCutComponent?: "gis"; sourceCutDigest?:string; freshLane?: true; serveExisting?: true }>;

/** 🎮️ Admits only the complete root request for the playground owner. It stays free of the playground owner's modules so a provider closure that names the request reaches no generated output.
 * @see ../🧬️schema/🔣️.json */
export function rootDevPlaygroundRequestV1(argv: readonly string[]): PlaygroundServeRequestV1 | null {
  const { prefix, operands, publishedEmitterFlag, sourceCutFlag, sourceCutGisFlag, sourceCutGisDigestPrefix, freshLaneFlag, serveExistingFlag } = schema.$defs.PlaygroundProtocol.const;
  if (!prefix.every((word, index) => argv[index] === word) || argv.length < operands) return null;
  const [, , variant, renderer, profile] = argv;
  let publishedEmitter: string | undefined, sourceCut = false, sourceCutComponent: "gis" | undefined, sourceCutDigest:string|undefined, freshLane = false, serveExisting = false;
  for (let index = operands; index < argv.length; index++) {
    const flag = argv[index]!;
    if (flag === freshLaneFlag && !freshLane) freshLane = true;
    else if (flag === serveExistingFlag && !serveExisting) serveExisting = true;
    else if (flag === publishedEmitterFlag && publishedEmitter === undefined && argv[index + 1] !== undefined) publishedEmitter = argv[++index];
    else if (index === argv.length - 1 && sourceCutOptionV1(flag)) {
      sourceCut = true;
      if(flag.startsWith(sourceCutGisDigestPrefix)){sourceCutComponent="gis";sourceCutDigest=flag.slice(sourceCutGisDigestPrefix.length);}
      else if(flag===sourceCutGisFlag)sourceCutComponent="gis";
      else if(flag!==sourceCutFlag)sourceCutDigest=flag.slice(sourceCutFlag.length+1);
    }
    else return null;
  }
  if (sourceCut && freshLane) return null;
  const request = { variant, renderer, profile, ...(publishedEmitter === undefined ? {} : { publishedEmitter }), ...(sourceCut ? { sourceCut: true } : {}), ...(sourceCutComponent ? { sourceCutComponent } : {}), ...(sourceCutDigest ? { sourceCutDigest } : {}), ...(freshLane ? { freshLane: true } : {}), ...(serveExisting ? { serveExisting: true } : {}) };
  if (validateJsonSchemaSubset(schema.$defs.PlaygroundRequest, request).length) return null;
  return Object.freeze(request as PlaygroundServeRequestV1);
}
