import { normWireInteger, normWireObject, type NormWireReader, normWireRange, normWireRequired, normWireString } from "@semio-tech/norm-js/registry/contract";
import { type Vdi3805ExtensionBag, parseVdi3805ExtensionBag } from "../../../📸️snapshot/🟦️.ts";

export interface ChangeRecordExtensions {
  id: string;
  recordIndex: number;
  newExtensions: Vdi3805ExtensionBag;
}

export const parseChangeRecordExtensions: NormWireReader<ChangeRecordExtensions> = normWireObject<ChangeRecordExtensions>({ id: normWireRequired(normWireString), recordIndex: normWireRequired(normWireRange(normWireInteger, {"minimum":0})), newExtensions: normWireRequired(parseVdi3805ExtensionBag) });
