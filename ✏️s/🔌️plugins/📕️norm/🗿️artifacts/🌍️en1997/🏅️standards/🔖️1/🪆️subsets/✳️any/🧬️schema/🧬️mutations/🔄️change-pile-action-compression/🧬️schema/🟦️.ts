/** 🏛️ `change-pile-action-compression` wire twin: the leaf payload `ChangePileActionCompression`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireLiteral, normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangePileActionCompression {
  mutation: "changePileActionCompression";
  pileId: string;
  id: string;
  newCompression: number;
}

export const parseChangePileActionCompression: NormWireReader<ChangePileActionCompression> = normWireObject<ChangePileActionCompression>({ mutation: normWireRequired(normWireLiteral("changePileActionCompression")), pileId: normWireRequired(normWireString), id: normWireRequired(normWireString), newCompression: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
