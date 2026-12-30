/** 🧱️ `change-emb-wall-mobilisation` wire twin: the leaf payload `ChangeEmbWallMobilisation`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireLiteral, normWireNullable, normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeEmbWallMobilisation {
  mutation: "changeEmbWallMobilisation";
  id: string;
  passiveMobilisation: number | null;
}

export const parseChangeEmbWallMobilisation: NormWireReader<ChangeEmbWallMobilisation> = normWireObject<ChangeEmbWallMobilisation>({ mutation: normWireRequired(normWireLiteral("changeEmbWallMobilisation")), id: normWireRequired(normWireString), passiveMobilisation: normWireRequired(normWireNullable(normWireRange(normWireNumber, {"maximum":1,"exclusiveMinimum":0}))) });
