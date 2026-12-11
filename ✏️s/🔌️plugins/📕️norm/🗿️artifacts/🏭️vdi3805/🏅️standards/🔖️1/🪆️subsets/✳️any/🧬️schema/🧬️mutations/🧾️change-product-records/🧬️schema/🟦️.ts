/** 🧾️ Product native record field mutation wire twin. */
import { normWireArray, normWireInteger, normWireObject, type NormWireReader, normWireRange, normWireRequired, normWireString } from "@semio-tech/norm-js/registry/contract";
export interface ChangeProductRecords { id: string; recordIndex: number; newFields: string[]; }
export const parseChangeProductRecords: NormWireReader<ChangeProductRecords> = normWireObject<ChangeProductRecords>({ id: normWireRequired(normWireString), recordIndex: normWireRequired(normWireRange(normWireInteger, { minimum: 0 })), newFields: normWireRequired(normWireArray(normWireString)) });
