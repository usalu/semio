/** 🖼️ Type 5 evidence mutation payload. */
import { normWireNullable, normWireObject, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";
import { parseType5Evidence, type Type5Evidence } from "../../../📸️snapshot/🟦️.ts";

export interface SetProductType5Evidence {
  productId: string;
  variantId: string | null;
  newEvidence: Type5Evidence | null;
}
export const parseSetProductType5Evidence: NormWireReader<SetProductType5Evidence> = normWireObject<SetProductType5Evidence>({ productId: normWireRequired(normWireString), variantId: normWireRequired(normWireNullable(normWireString)), newEvidence: normWireRequired(normWireNullable(parseType5Evidence)) });
