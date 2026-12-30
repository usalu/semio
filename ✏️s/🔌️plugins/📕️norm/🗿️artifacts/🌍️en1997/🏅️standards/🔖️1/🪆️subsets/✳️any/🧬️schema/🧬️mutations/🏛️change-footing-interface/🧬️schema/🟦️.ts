/** 🏛️ `change-footing-interface` wire twin: the leaf payload `ChangeFootingInterface`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireLiteral, normWireNullable, normWireNumber, normWireObject, normWireOptional, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeFootingInterface {
  mutation: "changeFootingInterface";
  id: string;
  frictionDeg?: number | null;
  reference?: string | null;
}

export const parseChangeFootingInterface: NormWireReader<ChangeFootingInterface> = normWireObject<ChangeFootingInterface>({ mutation: normWireRequired(normWireLiteral("changeFootingInterface")), id: normWireRequired(normWireString), frictionDeg: normWireOptional(normWireNullable(normWireRange(normWireNumber, {"minimum":0,"exclusiveMaximum":90}))), reference: normWireOptional(normWireNullable(normWireString)) });
