/** 🏗️ `change-pile-group-block-factor` wire twin: the leaf payload `ChangePileGroupBlockFactor`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireLiteral, normWireNullable, normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangePileGroupBlockFactor {
  mutation: "changePileGroupBlockFactor";
  id: string;
  blockBearingFactor: number | null;
}

export const parseChangePileGroupBlockFactor: NormWireReader<ChangePileGroupBlockFactor> = normWireObject<ChangePileGroupBlockFactor>({ mutation: normWireRequired(normWireLiteral("changePileGroupBlockFactor")), id: normWireRequired(normWireString), blockBearingFactor: normWireRequired(normWireNullable(normWireRange(normWireNumber, {"exclusiveMinimum":0}))) });
