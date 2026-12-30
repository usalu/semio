/** 🏷️ `change-concentrated-action` wire twin: the leaf payload `ChangeConcentratedAction`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireObject, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";
import { type En1996ConcentratedAction, parseEn1996ConcentratedAction } from "../../../📸️snapshot/🟦️.ts";

export interface ChangeConcentratedAction {
  wallId: string;
  loadCaseId: string;
  id: string;
  newAction: En1996ConcentratedAction;
}

export const parseChangeConcentratedAction: NormWireReader<ChangeConcentratedAction> = normWireObject<ChangeConcentratedAction>({ wallId: normWireRequired(normWireString), loadCaseId: normWireRequired(normWireString), id: normWireRequired(normWireString), newAction: normWireRequired(parseEn1996ConcentratedAction) });
