/** 🔅 Wire twin of the transparent area ratio mutation. */
import { normWireLiteral, normWireNullable, normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString } from "@semio-tech/norm-js/registry/contract";
import type { NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeElementTransparentAreaRatio {
  mutation: "changeElementTransparentAreaRatio";
  elementId: string;
  newTransparentAreaRatio: number | null;
}

export const parseChangeElementTransparentAreaRatio: NormWireReader<ChangeElementTransparentAreaRatio> = normWireObject<ChangeElementTransparentAreaRatio>({
  mutation: normWireRequired(normWireLiteral("changeElementTransparentAreaRatio")),
  elementId: normWireRequired(normWireString),
  newTransparentAreaRatio: normWireRequired(normWireNullable(normWireRange(normWireNumber, { minimum: 0, maximum: 1 }))),
});
