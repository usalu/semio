import { Buffer } from "node:buffer";

type ColumnNameFixture = Readonly<{ entityId: number; globalId: string; ownerHistoryId: number }>;

const stepLabel = (label: string | null) => label === null ? "$" : `'${label.replaceAll("'", "''")}'`;

/** 🧱️ Replaces only the Name token of the pinned simple official column record. */
export function replaceOfficialColumnNameV1(source: Buffer, fixture: ColumnNameFixture, original: string | null, replacement: string | null): Buffer | undefined {
  const { entityId, globalId, ownerHistoryId } = fixture;
  if (!Number.isSafeInteger(entityId) || entityId < 1 || !Number.isSafeInteger(ownerHistoryId) || ownerHistoryId < 1 ||
      !/^[0-3][0-9A-Za-z_$]{21}$/u.test(globalId) || [original, replacement].some(label => label !== null && (label.length > 255 || label.includes("\\") || !/^[ -~]*$/u.test(label)))) return;
  const text = source.toString("utf8");
  if (!Buffer.from(text).equals(source)) return;
  const prefix = new RegExp(`^[ \\t]*#${entityId}[ \\t]*=[ \\t]*IFCCOLUMN[ \\t]*\\('${globalId.replaceAll("$", "\\$")}',[ \\t]*#${ownerHistoryId},[ \\t]*`, "mu");
  const owner = new RegExp(`^[ \\t]*#${entityId}[ \\t]*=`, "gmu");
  const match = prefix.exec(text);
  if (!match || [...text.matchAll(owner)].length !== 1) return;
  const start = match.index + match[0].length;
  const from = stepLabel(original);
  if (text.slice(start, start + from.length) !== from || !/^[ \t]*,/u.test(text.slice(start + from.length))) return;
  const offset = Buffer.byteLength(text.slice(0, start));
  return Buffer.concat([source.subarray(0, offset), Buffer.from(stepLabel(replacement)), source.subarray(offset + Buffer.byteLength(from))]);
}
