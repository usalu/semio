import type {Binary64} from "@semio-tech/framework/value/ieee754";
import type { EXAGGERATION_MAXIMUM, EXAGGERATION_MINIMUM } from "../../🟦️.ts";
/** 🎚️ `change-exaggeration` mutation payload — sets the terrain's vertical exaggeration scalar. */
export interface ChangeExaggeration {
  /** ↔️ From {@link EXAGGERATION_MINIMUM} to {@link EXAGGERATION_MAXIMUM}. */
  newExaggeration: Binary64;
}

/** 🔖️ Semantic descriptor mirror: verb=`change` entity=`exaggeration` kind=`change-exaggeration` record=`ChangedExaggeration`. */
export const ChangeExaggerationKind = "change-exaggeration" as const;
