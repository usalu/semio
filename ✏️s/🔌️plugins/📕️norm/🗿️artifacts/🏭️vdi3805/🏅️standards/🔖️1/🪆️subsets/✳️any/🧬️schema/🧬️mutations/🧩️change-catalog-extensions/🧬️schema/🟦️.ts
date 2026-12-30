import { normWireObject, type NormWireReader, normWireRequired } from "@semio-tech/norm-js/registry/contract";
import { type Vdi3805ExtensionBag, parseVdi3805ExtensionBag } from "../../../📸️snapshot/🟦️.ts";

export interface ChangeCatalogExtensions {
  newExtensions: Vdi3805ExtensionBag;
}

export const parseChangeCatalogExtensions: NormWireReader<ChangeCatalogExtensions> = normWireObject<ChangeCatalogExtensions>({ newExtensions: normWireRequired(parseVdi3805ExtensionBag) });
