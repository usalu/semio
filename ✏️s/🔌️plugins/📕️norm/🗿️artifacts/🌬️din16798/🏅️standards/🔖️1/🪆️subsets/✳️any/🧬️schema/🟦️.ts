/** 🧬️ `Din16798Artifact` wire twin: the artifact document across its state lanes, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `📇️registry/🧬️contract/🏭️generator/🟦️.ts`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireArray, normWireDefault, normWireLiteral, normWireNullable, normWireNumber, normWireObject, type NormWireReader, normWireRef, normWireRequired } from "@semio-tech/norm-js/registry/contract";
import { type Din16798EnvelopePressureTestEvidence, type Din16798SiteWindEvidence, type Din16798SteadyPressureEvidence, type Din16798VentSystemDocument, type Din16798ZoneDocument, parseDin16798EnvelopePressureTestEvidence, parseDin16798SiteWindEvidence, parseDin16798SteadyPressureEvidence, parseDin16798VentSystemDocument, parseDin16798ZoneDocument } from "./📸️snapshot/🟦️.ts";

export interface Din16798Artifact {
  /** @state artifact */
  annex: "En" | "De";
  /** @state artifact */
  thetaRmC: number;
  /** @state artifact */
  outdoorCo2Ppm: number;
  /** @state artifact */
  zones: Din16798ZoneDocument[];
  /** @state artifact */
  ventSystems: Din16798VentSystemDocument[];
  /** @state artifact */
  envelopeN50HInv: number;
  /** @state artifact */
  envelopeVolumeM3: number;
  /** @state artifact */
  cellarAreaM2: number;
  /** @state artifact */
  cellarVentilationM3H: number;
  /** @state artifact */
  nightSetbackK: number;
  /** @state artifact */
  envelopePressureTest: Din16798EnvelopePressureTestEvidence | null;
  /** @state artifact */
  siteWind: Din16798SiteWindEvidence | null;
  /** @state artifact */
  steadyPressure: Din16798SteadyPressureEvidence | null;
}

export const parseDin16798Artifact: NormWireReader<Din16798Artifact> = normWireObject<Din16798Artifact>({
  annex: normWireRequired(normWireLiteral("En", "De")),
  thetaRmC: normWireRequired(normWireNumber),
  outdoorCo2Ppm: normWireRequired(normWireNumber),
  zones: normWireRequired(normWireArray(normWireRef(() => parseDin16798ZoneDocument))),
  ventSystems: normWireRequired(normWireArray(normWireRef(() => parseDin16798VentSystemDocument))),
  envelopeN50HInv: normWireRequired(normWireNumber),
  envelopeVolumeM3: normWireRequired(normWireNumber),
  cellarAreaM2: normWireRequired(normWireNumber),
  cellarVentilationM3H: normWireRequired(normWireNumber),
  nightSetbackK: normWireRequired(normWireNumber),
  envelopePressureTest: normWireDefault(normWireNullable(normWireRef(() => parseDin16798EnvelopePressureTestEvidence)), () => null),
  siteWind: normWireDefault(normWireNullable(normWireRef(() => parseDin16798SiteWindEvidence)), () => null),
  steadyPressure: normWireDefault(normWireNullable(normWireRef(() => parseDin16798SteadyPressureEvidence)), () => null),
});
