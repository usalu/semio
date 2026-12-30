/** 🧺️ `Din16798Mutation` wire twin: the mutation aggregate, branch for branch as `./🔣️.json` spells it, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `📇️registry/🧬️contract/🏭️generator/🟦️.ts`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireExternal, type NormWireReader } from "@semio-tech/norm-js/registry/contract";
import { type ChangeEnvelopePressureTest, parseChangeEnvelopePressureTest } from "./📐️change-envelope-pressure-test/🧬️schema/🟦️.ts";
import { type ChangeSiteWind, parseChangeSiteWind } from "./💨️change-site-wind/🧬️schema/🟦️.ts";
import { type ChangeSteadyPressure, parseChangeSteadyPressure } from "./🌀️change-steady-pressure/🧬️schema/🟦️.ts";
import { type ChangeVentFanRunHours, parseChangeVentFanRunHours } from "./⏱️change-vent-fan-run-hours/🧬️schema/🟦️.ts";
import { type ChangeZoneTOpSummer, parseChangeZoneTOpSummer } from "./☀️change-zone-t-op-summer/🧬️schema/🟦️.ts";
import { type ChangeVentHeatRecovery, parseChangeVentHeatRecovery } from "./♻️change-vent-heat-recovery/🧬️schema/🟦️.ts";
import { type ChangeVentSystemType, parseChangeVentSystemType } from "./⚙️change-vent-system-type/🧬️schema/🟦️.ts";
import { type ChangeZoneTOpWinter, parseChangeZoneTOpWinter } from "./❄️change-zone-t-op-winter/🧬️schema/🟦️.ts";
import { type InsertZone, parseInsertZone } from "./➕️insert-zone/🧬️schema/🟦️.ts";
import { parseRemoveZone, type RemoveZone } from "./➖️remove-zone/🧬️schema/🟦️.ts";
import { type ChangeCellarVentilation, parseChangeCellarVentilation } from "./🌀change-cellar-ventilation/🧬️schema/🟦️.ts";
import { type ChangeVentSfp, parseChangeVentSfp } from "./🌀️change-vent-sfp/🧬️schema/🟦️.ts";
import { type ChangeAnnex, parseChangeAnnex } from "./🌍️change-annex/🧬️schema/🟦️.ts";
import { type ChangeNightSetback, parseChangeNightSetback } from "./🌙️change-night-setback/🧬️schema/🟦️.ts";
import { type ChangeVentFanFlow, parseChangeVentFanFlow } from "./🌪️change-vent-fan-flow/🧬️schema/🟦️.ts";
import { type ChangeOutdoorCo2, parseChangeOutdoorCo2 } from "./🌫️change-outdoor-co2/🧬️schema/🟦️.ts";
import { type ChangeVentDesignAirflow, parseChangeVentDesignAirflow } from "./🌬️change-vent-design-airflow/🧬️schema/🟦️.ts";
import { type ChangeVentSfpClass, parseChangeVentSfpClass } from "./🎓️change-vent-sfp-class/🧬️schema/🟦️.ts";
import { type ChangeZoneMetabolicRate, parseChangeZoneMetabolicRate } from "./🏃️change-zone-metabolic-rate/🧬️schema/🟦️.ts";
import { type ChangeCellarArea, parseChangeCellarArea } from "./🏚️change-cellar-area/🧬️schema/🟦️.ts";
import { type ChangeVentOdaClass, parseChangeVentOdaClass } from "./🏞️change-vent-oda-class/🧬️schema/🟦️.ts";
import { type ChangeEnvelopeN50, parseChangeEnvelopeN50 } from "./🏠️change-envelope-n50/🧬️schema/🟦️.ts";
import { type ChangeZoneUsageType, parseChangeZoneUsageType } from "./🏢️change-zone-usage-type/🧬️schema/🟦️.ts";
import { type ChangeZonePollutionClass, parseChangeZonePollutionClass } from "./🏭️change-zone-pollution-class/🧬️schema/🟦️.ts";
import { type ChangeZoneName, parseChangeZoneName } from "./🏷️change-zone-name/🧬️schema/🟦️.ts";
import { type ChangeZoneClothing, parseChangeZoneClothing } from "./👔change-zone-clothing/🧬️schema/🟦️.ts";
import { type ChangeZoneOccupants, parseChangeZoneOccupants } from "./👥️change-zone-occupants/🧬️schema/🟦️.ts";
import { type ChangeZoneIlluminance, parseChangeZoneIlluminance } from "./💡change-zone-illuminance/🧬️schema/🟦️.ts";
import { type ChangeVentHumidificationRequired, parseChangeVentHumidificationRequired } from "./💦change-vent-humidification-required/🧬️schema/🟦️.ts";
import { type ChangeZoneRh, parseChangeZoneRh } from "./💧️change-zone-rh/🧬️schema/🟦️.ts";
import { type ChangeZoneAirSpeed, parseChangeZoneAirSpeed } from "./💨change-zone-air-speed/🧬️schema/🟦️.ts";
import { type ChangeZoneOutdoorAir, parseChangeZoneOutdoorAir } from "./💨️change-zone-outdoor-air/🧬️schema/🟦️.ts";
import { type ChangeZoneTurbulence, parseChangeZoneTurbulence } from "./💨change-zone-turbulence/🧬️schema/🟦️.ts";
import { type ChangeVentInspection, parseChangeVentInspection } from "./📅️change-vent-inspection/🧬️schema/🟦️.ts";
import { type ChangeZoneFloorArea, parseChangeZoneFloorArea } from "./📐️change-zone-floor-area/🧬️schema/🟦️.ts";
import { type ChangeZoneVentMethod, parseChangeZoneVentMethod } from "./📐️change-zone-vent-method/🧬️schema/🟦️.ts";
import { type ChangeVentName, parseChangeVentName } from "./📛change-vent-name/🧬️schema/🟦️.ts";
import { type ChangeEnvelopeVolume, parseChangeEnvelopeVolume } from "./📦️change-envelope-volume/🧬️schema/🟦️.ts";
import { type ChangeThetaRm, parseChangeThetaRm } from "./🔄️change-theta-rm/🧬️schema/🟦️.ts";
import { type ChangeZoneNoise, parseChangeZoneNoise } from "./🔊️change-zone-noise/🧬️schema/🟦️.ts";
import { type ChangeZoneVentSystemId, parseChangeZoneVentSystemId } from "./🔗change-zone-vent-system-id/🧬️schema/🟦️.ts";
import { type ChangeVentDuctLeakage, parseChangeVentDuctLeakage } from "./🕳️change-vent-duct-leakage/🧬️schema/🟦️.ts";
import { parseRemoveVentSystem, type RemoveVentSystem } from "./🗑️remove-vent-system/🧬️schema/🟦️.ts";
import { type ChangeVentDuctTestPressure, parseChangeVentDuctTestPressure } from "./🧪change-vent-duct-test-pressure/🧬️schema/🟦️.ts";
import { type ChangeZoneComfortModel, parseChangeZoneComfortModel } from "./🧭️change-zone-comfort-model/🧬️schema/🟦️.ts";
import { type ChangeVentDuctClass, parseChangeVentDuctClass } from "./🧱change-vent-duct-class/🧬️schema/🟦️.ts";
import { type ChangeVentFilterSup, parseChangeVentFilterSup } from "./🧽change-vent-filter-sup/🧬️schema/🟦️.ts";
import { type ChangeVentId, parseChangeVentId } from "./🪪change-vent-id/🧬️schema/🟦️.ts";
import { type ChangeZoneCo2, parseChangeZoneCo2 } from "./🫧change-zone-co2/🧬️schema/🟦️.ts";
import { type ChangeVentHumidificationProvided, parseChangeVentHumidificationProvided } from "./🚿change-vent-humidification-provided/🧬️schema/🟦️.ts";
import { type ChangeZoneLocalThermalComfort, parseChangeZoneLocalThermalComfort } from "./🌡️change-zone-local-thermal-comfort/🧬️schema/🟦️.ts";
import { type ClearZoneLocalThermalComfort, parseClearZoneLocalThermalComfort } from "./🧊️clear-zone-local-thermal-comfort/🧬️schema/🟦️.ts";
import { type ChangeZoneHourlyComfort, parseChangeZoneHourlyComfort } from "./🗓️change-zone-hourly-comfort/🧬️schema/🟦️.ts";
import { type ClearZoneHourlyComfort, parseClearZoneHourlyComfort } from "./🧹️clear-zone-hourly-comfort/🧬️schema/🟦️.ts";
import { type ChangeVentMonthlyFanEvidence, parseChangeVentMonthlyFanEvidence } from "./📅️change-vent-monthly-fan-evidence/🧬️schema/🟦️.ts";
import { type ClearVentMonthlyFanEvidence, parseClearVentMonthlyFanEvidence } from "./🧹️clear-vent-monthly-fan-evidence/🧬️schema/🟦️.ts";
import { type ChangeVentInspectionEvidence, parseChangeVentInspectionEvidence } from "./🗂️change-vent-inspection-evidence/🧬️schema/🟦️.ts";
import { type ClearVentInspectionEvidence, parseClearVentInspectionEvidence } from "./🧽️clear-vent-inspection-evidence/🧬️schema/🟦️.ts";
import { type ChangeZoneUnoccupiedVentilation, parseChangeZoneUnoccupiedVentilation } from "./🌛️change-zone-unoccupied-ventilation/🧬️schema/🟦️.ts";
import { type ClearZoneUnoccupiedVentilation, parseClearZoneUnoccupiedVentilation } from "./🌜️clear-zone-unoccupied-ventilation/🧬️schema/🟦️.ts";
import { type ChangeZoneVentilationEffectiveness, parseChangeZoneVentilationEffectiveness } from "./🌡️change-zone-ventilation-effectiveness/🧬️schema/🟦️.ts";
import { type ClearZoneVentilationEffectiveness, parseClearZoneVentilationEffectiveness } from "./🌡️clear-zone-ventilation-effectiveness/🧬️schema/🟦️.ts";
import { type ChangeZoneVentilationEffectivenessReference, parseChangeZoneVentilationEffectivenessReference } from "./📎️change-zone-ventilation-effectiveness-reference/🧬️schema/🟦️.ts";
import { type ClearZoneVentilationEffectivenessReference, parseClearZoneVentilationEffectivenessReference } from "./📎️clear-zone-ventilation-effectiveness-reference/🧬️schema/🟦️.ts";
import { type ChangeZoneLocalAirTemperatureC, parseChangeZoneLocalAirTemperatureC } from "./🌡️change-zone-local-air-temperature-c/🧬️schema/🟦️.ts";
import { type ClearZoneLocalAirTemperatureC, parseClearZoneLocalAirTemperatureC } from "./🌡️clear-zone-local-air-temperature-c/🧬️schema/🟦️.ts";
import { type ChangeZoneMechanicalCooling, parseChangeZoneMechanicalCooling } from "./🆒️change-zone-mechanical-cooling/🧬️schema/🟦️.ts";
import { type ChangeZoneComfortCategory, parseChangeZoneComfortCategory } from "./🛋️change-zone-comfort-category/🧬️schema/🟦️.ts";
import { type ChangeZoneId, parseChangeZoneId } from "./🆔️change-zone-id/🧬️schema/🟦️.ts";
import { type InsertVentSystem, parseInsertVentSystem } from "./🆕️insert-vent-system/🧬️schema/🟦️.ts";

export type Din16798Mutation =
  | { ChangeEnvelopePressureTest: ChangeEnvelopePressureTest }
  | { ChangeSiteWind: ChangeSiteWind }
  | { ChangeSteadyPressure: ChangeSteadyPressure }
  | { ChangeAnnex: ChangeAnnex }
  | { ChangeThetaRm: ChangeThetaRm }
  | { ChangeOutdoorCo2: ChangeOutdoorCo2 }
  | { ChangeEnvelopeN50: ChangeEnvelopeN50 }
  | { ChangeEnvelopeVolume: ChangeEnvelopeVolume }
  | { ChangeCellarArea: ChangeCellarArea }
  | { ChangeCellarVentilation: ChangeCellarVentilation }
  | { ChangeNightSetback: ChangeNightSetback }
  | { InsertZone: InsertZone }
  | { RemoveZone: RemoveZone }
  | { ChangeZoneUsageType: ChangeZoneUsageType }
  | { ChangeZoneFloorArea: ChangeZoneFloorArea }
  | { ChangeZoneOccupants: ChangeZoneOccupants }
  | { ChangeZoneComfortCategory: ChangeZoneComfortCategory }
  | { ChangeZonePollutionClass: ChangeZonePollutionClass }
  | { ChangeZoneComfortModel: ChangeZoneComfortModel }
  | { ChangeZoneTOpWinter: ChangeZoneTOpWinter }
  | { ChangeZoneTOpSummer: ChangeZoneTOpSummer }
  | { ChangeZoneAirSpeed: ChangeZoneAirSpeed }
  | { ChangeZoneClothing: ChangeZoneClothing }
  | { ChangeZoneMetabolicRate: ChangeZoneMetabolicRate }
  | { ChangeZoneRh: ChangeZoneRh }
  | { ChangeZoneOutdoorAir: ChangeZoneOutdoorAir }
  | { ChangeZoneCo2: ChangeZoneCo2 }
  | { ChangeZoneIlluminance: ChangeZoneIlluminance }
  | { ChangeZoneNoise: ChangeZoneNoise }
  | { ChangeZoneVentSystemId: ChangeZoneVentSystemId }
  | { ChangeZoneTurbulence: ChangeZoneTurbulence }
  | { ChangeZoneVentMethod: ChangeZoneVentMethod }
  | { InsertVentSystem: InsertVentSystem }
  | { RemoveVentSystem: RemoveVentSystem }
  | { ChangeVentSystemType: ChangeVentSystemType }
  | { ChangeVentSfp: ChangeVentSfp }
  | { ChangeVentSfpClass: ChangeVentSfpClass }
  | { ChangeVentHeatRecovery: ChangeVentHeatRecovery }
  | { ChangeVentOdaClass: ChangeVentOdaClass }
  | { ChangeVentFilterSup: ChangeVentFilterSup }
  | { ChangeVentInspection: ChangeVentInspection }
  | { ChangeVentDuctClass: ChangeVentDuctClass }
  | { ChangeVentDuctLeakage: ChangeVentDuctLeakage }
  | { ChangeVentDesignAirflow: ChangeVentDesignAirflow }
  | { ChangeZoneName: ChangeZoneName }
  | { ChangeZoneId: ChangeZoneId }
  | { ChangeVentName: ChangeVentName }
  | { ChangeVentId: ChangeVentId }
  | { ChangeVentFanFlow: ChangeVentFanFlow }
  | { ChangeVentFanRunHours: ChangeVentFanRunHours }
  | { ChangeVentDuctTestPressure: ChangeVentDuctTestPressure }
  | { ChangeVentHumidificationRequired: ChangeVentHumidificationRequired }
  | { ChangeVentHumidificationProvided: ChangeVentHumidificationProvided }
  | { ChangeZoneLocalThermalComfort: ChangeZoneLocalThermalComfort }
  | { ClearZoneLocalThermalComfort: ClearZoneLocalThermalComfort }
  | { ChangeZoneHourlyComfort: ChangeZoneHourlyComfort }
  | { ClearZoneHourlyComfort: ClearZoneHourlyComfort }
  | { ChangeVentMonthlyFanEvidence: ChangeVentMonthlyFanEvidence }
  | { ClearVentMonthlyFanEvidence: ClearVentMonthlyFanEvidence }
  | { ChangeVentInspectionEvidence: ChangeVentInspectionEvidence }
  | { ClearVentInspectionEvidence: ClearVentInspectionEvidence }
  | { ChangeZoneUnoccupiedVentilation: ChangeZoneUnoccupiedVentilation }
  | { ClearZoneUnoccupiedVentilation: ClearZoneUnoccupiedVentilation }
  | { ChangeZoneVentilationEffectiveness: ChangeZoneVentilationEffectiveness }
  | { ClearZoneVentilationEffectiveness: ClearZoneVentilationEffectiveness }
  | { ChangeZoneVentilationEffectivenessReference: ChangeZoneVentilationEffectivenessReference }
  | { ClearZoneVentilationEffectivenessReference: ClearZoneVentilationEffectivenessReference }
  | { ChangeZoneLocalAirTemperatureC: ChangeZoneLocalAirTemperatureC }
  | { ClearZoneLocalAirTemperatureC: ClearZoneLocalAirTemperatureC }
  | { ChangeZoneMechanicalCooling: ChangeZoneMechanicalCooling };

export const parseDin16798Mutation: NormWireReader<Din16798Mutation> = normWireExternal<Din16798Mutation>({
  ChangeEnvelopePressureTest: parseChangeEnvelopePressureTest,
  ChangeSiteWind: parseChangeSiteWind,
  ChangeSteadyPressure: parseChangeSteadyPressure,
  ChangeAnnex: parseChangeAnnex,
  ChangeThetaRm: parseChangeThetaRm,
  ChangeOutdoorCo2: parseChangeOutdoorCo2,
  ChangeEnvelopeN50: parseChangeEnvelopeN50,
  ChangeEnvelopeVolume: parseChangeEnvelopeVolume,
  ChangeCellarArea: parseChangeCellarArea,
  ChangeCellarVentilation: parseChangeCellarVentilation,
  ChangeNightSetback: parseChangeNightSetback,
  InsertZone: parseInsertZone,
  RemoveZone: parseRemoveZone,
  ChangeZoneUsageType: parseChangeZoneUsageType,
  ChangeZoneFloorArea: parseChangeZoneFloorArea,
  ChangeZoneOccupants: parseChangeZoneOccupants,
  ChangeZoneComfortCategory: parseChangeZoneComfortCategory,
  ChangeZonePollutionClass: parseChangeZonePollutionClass,
  ChangeZoneComfortModel: parseChangeZoneComfortModel,
  ChangeZoneTOpWinter: parseChangeZoneTOpWinter,
  ChangeZoneTOpSummer: parseChangeZoneTOpSummer,
  ChangeZoneAirSpeed: parseChangeZoneAirSpeed,
  ChangeZoneClothing: parseChangeZoneClothing,
  ChangeZoneMetabolicRate: parseChangeZoneMetabolicRate,
  ChangeZoneRh: parseChangeZoneRh,
  ChangeZoneOutdoorAir: parseChangeZoneOutdoorAir,
  ChangeZoneCo2: parseChangeZoneCo2,
  ChangeZoneIlluminance: parseChangeZoneIlluminance,
  ChangeZoneNoise: parseChangeZoneNoise,
  ChangeZoneVentSystemId: parseChangeZoneVentSystemId,
  ChangeZoneTurbulence: parseChangeZoneTurbulence,
  ChangeZoneVentMethod: parseChangeZoneVentMethod,
  InsertVentSystem: parseInsertVentSystem,
  RemoveVentSystem: parseRemoveVentSystem,
  ChangeVentSystemType: parseChangeVentSystemType,
  ChangeVentSfp: parseChangeVentSfp,
  ChangeVentSfpClass: parseChangeVentSfpClass,
  ChangeVentHeatRecovery: parseChangeVentHeatRecovery,
  ChangeVentOdaClass: parseChangeVentOdaClass,
  ChangeVentFilterSup: parseChangeVentFilterSup,
  ChangeVentInspection: parseChangeVentInspection,
  ChangeVentDuctClass: parseChangeVentDuctClass,
  ChangeVentDuctLeakage: parseChangeVentDuctLeakage,
  ChangeVentDesignAirflow: parseChangeVentDesignAirflow,
  ChangeZoneName: parseChangeZoneName,
  ChangeZoneId: parseChangeZoneId,
  ChangeVentName: parseChangeVentName,
  ChangeVentId: parseChangeVentId,
  ChangeVentFanFlow: parseChangeVentFanFlow,
  ChangeVentFanRunHours: parseChangeVentFanRunHours,
  ChangeVentDuctTestPressure: parseChangeVentDuctTestPressure,
  ChangeVentHumidificationRequired: parseChangeVentHumidificationRequired,
  ChangeVentHumidificationProvided: parseChangeVentHumidificationProvided,
  ChangeZoneLocalThermalComfort: parseChangeZoneLocalThermalComfort,
  ClearZoneLocalThermalComfort: parseClearZoneLocalThermalComfort,
  ChangeZoneHourlyComfort: parseChangeZoneHourlyComfort,
  ClearZoneHourlyComfort: parseClearZoneHourlyComfort,
  ChangeVentMonthlyFanEvidence: parseChangeVentMonthlyFanEvidence,
  ClearVentMonthlyFanEvidence: parseClearVentMonthlyFanEvidence,
  ChangeVentInspectionEvidence: parseChangeVentInspectionEvidence,
  ClearVentInspectionEvidence: parseClearVentInspectionEvidence,
  ChangeZoneUnoccupiedVentilation: parseChangeZoneUnoccupiedVentilation,
  ClearZoneUnoccupiedVentilation: parseClearZoneUnoccupiedVentilation,
  ChangeZoneVentilationEffectiveness: parseChangeZoneVentilationEffectiveness,
  ClearZoneVentilationEffectiveness: parseClearZoneVentilationEffectiveness,
  ChangeZoneVentilationEffectivenessReference: parseChangeZoneVentilationEffectivenessReference,
  ClearZoneVentilationEffectivenessReference: parseClearZoneVentilationEffectivenessReference,
  ChangeZoneLocalAirTemperatureC: parseChangeZoneLocalAirTemperatureC,
  ClearZoneLocalAirTemperatureC: parseClearZoneLocalAirTemperatureC,
  ChangeZoneMechanicalCooling: parseChangeZoneMechanicalCooling,
});
