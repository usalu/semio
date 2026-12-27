/** 📝️ Text representation for `stdio.tsv` (snapshot): the real IANA TSV body. */
export type TsvSnapshotText = string;

//#region 🚪️Parsers
/** 🚪️ Refusal of one instance position, the shape every `parse<Export>` below rejects with. */
export class stdioTsvIanaAnySnapshotTextGuardRefusal extends Error {
  readonly at: string;readonly why: string;
  constructor(at: string, why: string) {
    super(`${at}: ${why}`);
    this.at = at;
    this.why = why;
  }
}

const stdioTsvIanaAnySnapshotTextGuardReject = (at: string, why: string): never => {
  throw new stdioTsvIanaAnySnapshotTextGuardRefusal(at, why);
};

type stdioTsvIanaAnySnapshotTextGuardTextBounds = { readonly minLength?: number; readonly maxLength?: number; readonly pattern?: string };
type stdioTsvIanaAnySnapshotTextGuardRangeBounds = { readonly minimum?: number; readonly maximum?: number };
type stdioTsvIanaAnySnapshotTextGuardSizeBounds = { readonly minItems?: number; readonly maxItems?: number };

export const stdioTsvIanaAnySnapshotTextGuardObject = (value: unknown, at: string): Readonly<Record<string, unknown>> =>
  value !== null && typeof value === "object" && !Array.isArray(value) ? (value as Record<string, unknown>) : stdioTsvIanaAnySnapshotTextGuardReject(at, "value is not an object");
export const stdioTsvIanaAnySnapshotTextGuardArray = (value: unknown, at: string, bounds: stdioTsvIanaAnySnapshotTextGuardSizeBounds = {}): readonly unknown[] => {
  if (!Array.isArray(value)) return stdioTsvIanaAnySnapshotTextGuardReject(at, "value is not an array");
  if (bounds.minItems !== undefined && value.length < bounds.minItems) stdioTsvIanaAnySnapshotTextGuardReject(at, `array has fewer than ${bounds.minItems} items`);
  if (bounds.maxItems !== undefined && value.length > bounds.maxItems) stdioTsvIanaAnySnapshotTextGuardReject(at, `array has more than ${bounds.maxItems} items`);
  return value;
};
export const stdioTsvIanaAnySnapshotTextGuardString = (value: unknown, at: string, bounds: stdioTsvIanaAnySnapshotTextGuardTextBounds = {}): string => {
  if (typeof value !== "string") return stdioTsvIanaAnySnapshotTextGuardReject(at, "value is not a string");
  const length = [...value].length;
  if (bounds.minLength !== undefined && length < bounds.minLength) stdioTsvIanaAnySnapshotTextGuardReject(at, `string is shorter than ${bounds.minLength}`);
  if (bounds.maxLength !== undefined && length > bounds.maxLength) stdioTsvIanaAnySnapshotTextGuardReject(at, `string is longer than ${bounds.maxLength}`);
  if (bounds.pattern !== undefined && !new RegExp(bounds.pattern, "u").test(value)) stdioTsvIanaAnySnapshotTextGuardReject(at, `string does not match ${bounds.pattern}`);
  return value;
};
export const stdioTsvIanaAnySnapshotTextGuardBoolean = (value: unknown, at: string): boolean => (typeof value === "boolean" ? value : stdioTsvIanaAnySnapshotTextGuardReject(at, "value is not a boolean"));
export const stdioTsvIanaAnySnapshotTextGuardNumber = (value: unknown, at: string, bounds: stdioTsvIanaAnySnapshotTextGuardRangeBounds = {}): number => {
  if (typeof value !== "number" || !Number.isFinite(value)) return stdioTsvIanaAnySnapshotTextGuardReject(at, "value is not a finite number");
  if (bounds.minimum !== undefined && value < bounds.minimum) stdioTsvIanaAnySnapshotTextGuardReject(at, `number is below ${bounds.minimum}`);
  if (bounds.maximum !== undefined && value > bounds.maximum) stdioTsvIanaAnySnapshotTextGuardReject(at, `number is above ${bounds.maximum}`);
  return value;
};
export const stdioTsvIanaAnySnapshotTextGuardInteger = (value: unknown, at: string, bounds: stdioTsvIanaAnySnapshotTextGuardRangeBounds = {}): number =>
  Number.isSafeInteger(value) ? stdioTsvIanaAnySnapshotTextGuardNumber(value, at, bounds) : stdioTsvIanaAnySnapshotTextGuardReject(at, "value is not an integer");
export const stdioTsvIanaAnySnapshotTextGuardMember = <T extends string>(value: unknown, at: string, members: readonly T[]): T =>
  members.includes(value as T) ? (value as T) : stdioTsvIanaAnySnapshotTextGuardReject(at, `value is not one of ${members.join(", ")}`);
export const stdioTsvIanaAnySnapshotTextGuardConstant = <T extends string | number | boolean>(value: unknown, at: string, expected: T): T =>
  value === expected ? expected : stdioTsvIanaAnySnapshotTextGuardReject(at, `value is not ${String(expected)}`);
//#endregion 🚪️Parsers

export function parseTsvSnapshotText(value: unknown, at = "$"): TsvSnapshotText {
  return stdioTsvIanaAnySnapshotTextGuardString(value, `${at}`);
}

/** 🧭️ A bounded TSV scan yields byte spans into an immutable, already UTF-8-validated source. */
export type TsvCursorEvent = { kind: "field"; start: number; end: number } | { kind: "row" } | { kind: "end"; lineEnding: "lf" | "crlf"; trailingNewline: boolean };
export interface TsvCursorAdvance { work: number; event?: TsvCursorEvent }

/** 🪜️ Detects the file-wide line ending before yielding fields; a grant charges bytes and transitions. */
export class TsvTextCursor {
  private phase: "detect" | "prepare" | "parse" | "end" | "done" = "detect";
  private position = 0;
  private previousCr = false;
  private crlf = false;
  private trailing = false;
  private bodyEnd = 0;
  private fieldStart = 0;
  private pendingCr = false;
  private pendingRow = false;
  private finalRow = false;
  constructor(readonly bytes: Uint8Array) {}

  progress(): { stage: "detect" | "parse" | "done"; offset: number; total: number } {
    const stage = this.phase === "detect" || this.phase === "prepare" ? "detect" : this.phase === "done" ? "done" : "parse";
    return { stage, offset: this.position, total: stage === "parse" ? this.bodyEnd : this.bytes.length };
  }

  advance(budget: number): TsvCursorAdvance {
    if (!Number.isSafeInteger(budget) || budget < 0) throw Error("invalid TSV cursor budget");
    let work = 0;
    while (work < budget) {
      if (this.pendingRow) {
        this.pendingRow = false;
        if (this.finalRow) this.phase = "end";
        return { work: work + 1, event: { kind: "row" } };
      }
      if (this.phase === "done") return { work };
      if (this.phase === "end") {
        this.phase = "done";
        return { work: work + 1, event: { kind: "end", lineEnding: this.crlf ? "crlf" : "lf", trailingNewline: this.trailing } };
      }
      if (this.phase === "detect") {
        if (this.position === this.bytes.length) { this.phase = "prepare"; work++; continue; }
        const byte = this.bytes[this.position++]!; work++;
        if (this.previousCr && byte === 10) { this.crlf = true; this.phase = "prepare"; }
        this.previousCr = byte === 13;
        continue;
      }
      if (this.phase === "prepare") {
        const length = this.bytes.length, n = this.crlf ? 2 : 1;
        this.trailing = length >= n && this.bytes[length - 1] === 10 && (!this.crlf || this.bytes[length - 2] === 13);
        this.bodyEnd = length - (this.trailing ? n : 0);
        this.position = 0; this.phase = this.bodyEnd === 0 ? "end" : "parse"; work++; continue;
      }
      if (this.position === this.bodyEnd) {
        this.pendingRow = true; this.finalRow = true;
        return { work: work + 1, event: { kind: "field", start: this.fieldStart, end: this.bodyEnd } };
      }
      const byte = this.bytes[this.position]!;
      if (this.pendingCr) {
        this.pendingCr = false;
        if (byte === 10) {
          const end = this.position - 1; this.position++; this.pendingRow = true; work++;
          const start = this.fieldStart; this.fieldStart = this.position;
          return { work, event: { kind: "field", start, end } };
        }
      }
      if (byte === 9 || (!this.crlf && byte === 10)) {
        const start = this.fieldStart, end = this.position++; this.fieldStart = this.position; this.pendingRow = byte === 10; work++;
        return { work, event: { kind: "field", start, end } };
      }
      this.pendingCr = this.crlf && byte === 13; this.position++; work++;
    }
    return { work };
  }
}
