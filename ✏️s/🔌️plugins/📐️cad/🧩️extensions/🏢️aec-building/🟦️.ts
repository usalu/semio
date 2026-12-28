// #region 🧭️Header
/** 🏗️ `@semio-tech/cad-js-module-aec-building` — building BIM STEP import profile. */
// #endregion 🧭️Header

import { core } from "@semio-tech/cad-js";
import stepImportProfile from "./🧬️schema/step-import-profile.json" with { type: "json" };

export const AEC_BUILDING_MODEL_DEFINITION_ID = stepImportProfile.modelDefinitionId;

// #region 📦️Register
/** 📦️ Registers building STEP import profile on the core engine. */
export function register(): () => void {
  return core.registerImportProfile(AEC_BUILDING_MODEL_DEFINITION_ID, {
    layerTypology: stepImportProfile.layerTypology as Readonly<Record<string, core.TypologyRef>>,
    fallbackTypology: stepImportProfile.fallbackTypology as core.TypologyRef,
  });
}
// #endregion 📦️Register

