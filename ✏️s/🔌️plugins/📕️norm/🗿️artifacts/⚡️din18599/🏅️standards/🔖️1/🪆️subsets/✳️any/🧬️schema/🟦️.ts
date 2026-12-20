/** 🧬️ `Din18599Artifact` wire twin: the artifact document across its state lanes, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `📇️registry/🧬️contract/🏭️generator/🟦️.ts`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { parseRenewables, parseThermalZone, parseEnvelopeElement, type Renewables, type ThermalZone, type EnvelopeElement } from "./📸️snapshot/🟦️.ts";
import { normWireLiteral, normWireBoolean, normWireArray, normWireDefault, normWireInteger, normWireNullable, normWireNumber, normWireObject, normWireRange, type NormWireReader, normWireRequired, normWireString } from "@semio-tech/norm-js/registry/contract";

export interface AirTreatmentEvidence { period: string; process: string; indicatorKwhPerM3H: number; airflowM3H: number; indicatorReference: string; airflowReference: string; scope: string; }
const parseAirTreatmentEvidence: NormWireReader<AirTreatmentEvidence> = normWireObject<AirTreatmentEvidence>({period: normWireRequired(normWireLiteral("annual","01","02","03","04","05","06","07","08","09","10","11","12")), process: normWireRequired(normWireLiteral("heating","cooling","humidification","dehumidification")), indicatorKwhPerM3H: normWireRequired(normWireRange(normWireNumber,{minimum:0})), airflowM3H: normWireRequired(normWireRange(normWireNumber,{minimum:0})), indicatorReference: normWireRequired(normWireString), airflowReference: normWireRequired(normWireString), scope: normWireRequired(normWireLiteral("nonResidentialMechanicalOutsideAir"))});

export interface ThermalBridgeCorrectionEvidence {
  category: "A" | "B";
  coverageConfirmed: boolean;
  bridges: { id: string; source: string; lengthM: number; actualPsiWMk: number; referencePsiWMk: number | null; }[];
}

const parseThermalBridgeCorrectionEvidence: NormWireReader<ThermalBridgeCorrectionEvidence> = normWireObject<ThermalBridgeCorrectionEvidence>({ category: normWireRequired(normWireLiteral("A", "B")), coverageConfirmed: normWireRequired(normWireBoolean), bridges: normWireRequired(normWireArray(normWireObject<{ id: string; source: string; lengthM: number; actualPsiWMk: number; referencePsiWMk: number | null; }>({ id: normWireRequired(normWireString), source: normWireRequired(normWireString), lengthM: normWireRequired(normWireNumber), actualPsiWMk: normWireRequired(normWireNumber), referencePsiWMk: normWireRequired(normWireNullable(normWireNumber)) }))) });

export interface Din18599Artifact {
  buildingCategory: string;
  attachment: string;
  useClass: string;
  method: string;
  netFloorAreaM2: number;
  heatedVolumeM3: number;
  gegQpFactor: number;
  deltaUWbWM2k: number;
  thermalBridgeCorrection: ThermalBridgeCorrectionEvidence | null;
  airTreatmentEvidence: AirTreatmentEvidence | null;
  automationClass: string;
  zones: ThermalZone[];
  elements: EnvelopeElement[];
  heating: { generationEfficiency: number; distributionEfficiency: number; storageEfficiency: number; transferEfficiency: number; energyCarrier: string; };
  dhw: { dwellingCount: number; specificDemandKwhPersonA: number; storageLossKwhA: number; distributionLossKwhA: number; energyCarrier: string; };
  ventilation: { airflowM3H: number; heatRecoveryEta: number; fanPowerW: number; };
  cooling: { plant: { eer: number; energyCarrier: string; } | null; };
  lighting: { controlFactor: number; };
  renewables: Renewables;
  climate: { thetaEC: number[]; gHWM2: number[]; };
  climateTable: { childId: string; target: { artifactId: string; dialect: { artifactKind: string; standard: string; subset: string; }; }; };
}

export const parseDin18599Artifact: NormWireReader<Din18599Artifact> = normWireObject<Din18599Artifact>({ buildingCategory: normWireRequired(normWireString), attachment: normWireRequired(normWireString), useClass: normWireRequired(normWireString), method: normWireRequired(normWireString), netFloorAreaM2: normWireRequired(normWireNumber), heatedVolumeM3: normWireRequired(normWireNumber), gegQpFactor: normWireRequired(normWireNumber), deltaUWbWM2k: normWireRequired(normWireNumber), airTreatmentEvidence: normWireDefault(normWireNullable(parseAirTreatmentEvidence), () => null), thermalBridgeCorrection: normWireRequired(normWireNullable(parseThermalBridgeCorrectionEvidence)), automationClass: normWireRequired(normWireString), zones: normWireRequired(normWireArray(parseThermalZone)), elements: normWireRequired(normWireArray(parseEnvelopeElement)), heating: normWireRequired(normWireObject<{ generationEfficiency: number; distributionEfficiency: number; storageEfficiency: number; transferEfficiency: number; energyCarrier: string; }>({ generationEfficiency: normWireRequired(normWireNumber), distributionEfficiency: normWireRequired(normWireNumber), storageEfficiency: normWireRequired(normWireNumber), transferEfficiency: normWireRequired(normWireNumber), energyCarrier: normWireRequired(normWireString) })), dhw: normWireRequired(normWireObject<{ dwellingCount: number; specificDemandKwhPersonA: number; storageLossKwhA: number; distributionLossKwhA: number; energyCarrier: string; }>({ dwellingCount: normWireRequired(normWireRange(normWireInteger, {"minimum":0,"maximum":4294967295})), specificDemandKwhPersonA: normWireRequired(normWireNumber), storageLossKwhA: normWireRequired(normWireNumber), distributionLossKwhA: normWireRequired(normWireNumber), energyCarrier: normWireRequired(normWireString) })), ventilation: normWireRequired(normWireObject<{ airflowM3H: number; heatRecoveryEta: number; fanPowerW: number; }>({ airflowM3H: normWireRequired(normWireNumber), heatRecoveryEta: normWireRequired(normWireNumber), fanPowerW: normWireRequired(normWireNumber) })), cooling: normWireRequired(normWireObject<{ plant: { eer: number; energyCarrier: string; } | null; }>({ plant: normWireRequired(normWireNullable(normWireObject<{ eer: number; energyCarrier: string; }>({ eer: normWireRequired(normWireNumber), energyCarrier: normWireRequired(normWireString) }))) })), lighting: normWireRequired(normWireObject<{ controlFactor: number; }>({ controlFactor: normWireRequired(normWireNumber) })), renewables: normWireRequired(parseRenewables), climate: normWireRequired(normWireObject<{ thetaEC: number[]; gHWM2: number[]; }>({ thetaEC: normWireRequired(normWireArray(normWireNumber, 12, 12)), gHWM2: normWireRequired(normWireArray(normWireRange(normWireNumber, {"minimum":0}), 12, 12)) })), climateTable: normWireRequired(normWireObject<{ childId: string; target: { artifactId: string; dialect: { artifactKind: string; standard: string; subset: string; }; }; }>({ childId: normWireRequired(normWireString), target: normWireRequired(normWireObject<{ artifactId: string; dialect: { artifactKind: string; standard: string; subset: string; }; }>({ artifactId: normWireRequired(normWireString), dialect: normWireRequired(normWireObject<{ artifactKind: string; standard: string; subset: string; }>({ artifactKind: normWireRequired(normWireString), standard: normWireRequired(normWireString), subset: normWireRequired(normWireString) })) })) })) });
