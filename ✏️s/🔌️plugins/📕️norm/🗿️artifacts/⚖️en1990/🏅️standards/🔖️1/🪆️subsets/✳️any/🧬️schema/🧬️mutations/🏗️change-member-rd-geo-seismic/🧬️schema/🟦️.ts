/** 🏗️ `change-member-rd-geo-seismic` wire twin: the leaf payload `ChangeMemberRdGeoSeismic`, exactly as `./🦀️.rs` writes it. Generated from `./🔣️.json`
 * by `repo schema twins generate`; readers judge structure, the schema's bounds stay Ajv's.
 * @see ./🔣️.json */
import { normWireLiteral, normWireNumber, normWireObject, normWireRange, normWireRequired, normWireString, type NormWireReader } from "@semio-tech/norm-js/registry/contract";

export interface ChangeMemberRdGeoSeismic {
  mutation: "changeMemberRdGeoSeismic";
  id: string;
  newRdGeoSeismic: number;
}

export const parseChangeMemberRdGeoSeismic: NormWireReader<ChangeMemberRdGeoSeismic> = normWireObject<ChangeMemberRdGeoSeismic>({ mutation: normWireRequired(normWireLiteral("changeMemberRdGeoSeismic")), id: normWireRequired(normWireString), newRdGeoSeismic: normWireRequired(normWireRange(normWireNumber, {"minimum":0})) });
