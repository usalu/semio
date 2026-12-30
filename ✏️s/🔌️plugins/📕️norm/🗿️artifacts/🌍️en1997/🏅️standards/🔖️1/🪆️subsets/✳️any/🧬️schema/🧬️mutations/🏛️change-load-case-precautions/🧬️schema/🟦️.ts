/** 🏛️ `change-load-case-precautions` wire twin: the leaf payload `ChangeLoadCasePrecautions`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireLiteral, normWireNullable, normWireObject, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";
import { type PrecautionConclusion, parsePrecautionConclusion } from "../../../📸️snapshot/🟦️.ts";

export interface ChangeLoadCasePrecautions {
  mutation: "changeLoadCasePrecautions";
  footingId: string;
  id: string;
  reference: string | null;
  assessment: string | null;
  conclusion: PrecautionConclusion | null;
}

export const parseChangeLoadCasePrecautions: NormWireReader<ChangeLoadCasePrecautions> = normWireObject<ChangeLoadCasePrecautions>({ mutation: normWireRequired(normWireLiteral("changeLoadCasePrecautions")), footingId: normWireRequired(normWireString), id: normWireRequired(normWireString), reference: normWireRequired(normWireNullable(normWireString)), assessment: normWireRequired(normWireNullable(normWireString)), conclusion: normWireRequired(normWireNullable(parsePrecautionConclusion)) });
