import {createHash} from "node:crypto";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};

/** 🏷️ The declared protocol of a stage overlay (`../🧬️schema/🔣️.json`). */
export const STAGE_RUN_PROTOCOL_V1=Object.freeze({...schema.definitions.Protocol.const});

/** 🏷️ The name of the throw-away overlay of one patch stage (and the lane label of agent sessions): the lane (letters, digits and `._-`, at most 16 characters) and the first 6 hex of the SHA-256 of the absolute stage folder.
 * @see ../🧪️tests/🐍️overlay-path.py the Python oracle of the mapping */
export function stageOverlayNameV1(directory:string,lane:string,rule:typeof STAGE_RUN_PROTOCOL_V1=STAGE_RUN_PROTOCOL_V1):string{
 const label=lane.replace(/[^A-Za-z0-9._-]+/gu,"-").replace(/^[^A-Za-z0-9]+/u,"").slice(0,rule.maximumLabelCharacters)||rule.fallbackLabel;
 return rule.prefix+label+"-"+createHash("sha256").update(directory,"utf8").digest("hex").slice(0,rule.hashCharacters);
}

