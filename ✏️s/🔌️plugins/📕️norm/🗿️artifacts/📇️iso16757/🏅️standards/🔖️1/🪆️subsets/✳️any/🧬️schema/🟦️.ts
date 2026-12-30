/** 🧬️ `Iso16757Artifact` wire twin: the artifact document across its state lanes, exactly as `./🦀️.rs` writes it. Kept by hand with `./🔣️.json`;
 * readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireMap, normWireObject, type NormWireReader, normWireRef, normWireRequired } from "@semio-tech/norm-js/registry/contract";
import { type Catalogue, type CatalogueValue, type Dictionary, type GeometryCatalogue, type Iso16757ExchangeProcess, parseCatalogue, parseCatalogueValue, parseDictionary, parseGeometryCatalogue, parseIso16757ExchangeProcess, parsePartNumberRule, parseScriptLimits, parseSelectionRequest, type PartNumberRule, type ScriptLimits, type SelectionRequest } from "./📸️snapshot/🟦️.ts";

export interface Iso16757Artifact {
  /** @state artifact */
  catalogue: Catalogue;
  /** @state artifact */
  dictionary: Dictionary;
  /** @state artifact */
  geometry: GeometryCatalogue;
  /** @state artifact */
  selection: SelectionRequest;
  /** @state artifact */
  partNumberRule: PartNumberRule;
  /** @state artifact */
  partNumberInputs: { [key: string]: CatalogueValue };
  /** @state artifact */
  scriptLimits: ScriptLimits;
  /** @state artifact */
  exchangeProcess: Iso16757ExchangeProcess;
}

export const parseIso16757Artifact: NormWireReader<Iso16757Artifact> = normWireObject<Iso16757Artifact>({ catalogue: normWireRequired(normWireRef(() => parseCatalogue)), dictionary: normWireRequired(normWireRef(() => parseDictionary)), geometry: normWireRequired(normWireRef(() => parseGeometryCatalogue)), selection: normWireRequired(normWireRef(() => parseSelectionRequest)), partNumberRule: normWireRequired(normWireRef(() => parsePartNumberRule)), partNumberInputs: normWireRequired(normWireMap(normWireRef(() => parseCatalogueValue))), scriptLimits: normWireRequired(normWireRef(() => parseScriptLimits)), exchangeProcess: normWireRequired(normWireRef(() => parseIso16757ExchangeProcess)) });
