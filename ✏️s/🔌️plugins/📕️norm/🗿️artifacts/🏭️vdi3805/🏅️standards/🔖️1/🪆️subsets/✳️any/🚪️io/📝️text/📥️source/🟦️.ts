/** 📥️ Bounded physical-line index over an owned copy of a VDI source. */
export type VdiSourceSpan = Readonly<{ start: number; end: number }>;
export type VdiSourceRecord = Readonly<{ start: number; contentEnd: number; end: number; fieldCount: number }>;
export type VdiSourceIndex = Readonly<{ sourceLength: number; records: readonly VdiSourceRecord[]; header: Readonly<{ sheet: VdiSourceSpan; edition: VdiSourceSpan; supplier: VdiSourceSpan }> }>;
export type VdiSourceLimits = Readonly<{ maxFileBytes: number; maxRecords: number; maxFieldBytes: number }>;
export type VdiSourceEnvelope = Readonly<{ index: VdiSourceIndex; read(span: VdiSourceSpan): Uint8Array }>;
const MAX = 0xffffffff;

/** 🧾️ Captures original bytes and exposes only bounded physical windows; no catalogue semantics are inferred. */
export function readVdiSource(input: Uint8Array, limits: VdiSourceLimits, cancelled: () => boolean = () => false): VdiSourceEnvelope {
  if (!(input instanceof Uint8Array) || ![limits.maxFileBytes, limits.maxRecords, limits.maxFieldBytes].every(value => Number.isSafeInteger(value) && value > 0 && value <= MAX)) throw new Error("limits");
  if (input.length === 0 || input.length > limits.maxFileBytes || input.length > MAX) throw new Error("file-limit");
  if (cancelled()) throw new Error("cancelled");
  const source = input.slice();
  const records: VdiSourceRecord[] = [];
  let start = 0;
  const append = (end: number, contentEnd: number) => {
    if (records.length >= limits.maxRecords) throw new Error("record-limit");
    let fieldStart = start, fieldCount = 1;
    for (let at = start; at <= contentEnd; at++) {
      if ((at & 4095) === 0 && cancelled()) throw new Error("cancelled");
      if (at === contentEnd || source[at] === 59) {
        if (at - fieldStart > limits.maxFieldBytes) throw new Error("field-limit");
        if (at !== contentEnd) { fieldCount++; fieldStart = at + 1; }
      }
    }
    records.push(Object.freeze({ start, contentEnd, end, fieldCount }));
    start = end;
  };
  for (let at = 0; at < source.length; at++) {
    if ((at & 4095) === 0 && cancelled()) throw new Error("cancelled");
    if (source[at] === 10) append(at + 1, at > start && source[at - 1] === 13 ? at - 1 : at);
  }
  if (start < source.length) append(source.length, source.length);
  const first = records[0];
  if (!first || first.fieldCount < 4 || first.contentEnd < 4 || source[0] !== 48 || source[1] !== 49 || source[2] !== 48 || source[3] !== 59) throw new Error("header");
  const headerFields: VdiSourceSpan[] = [];
  let fieldStart = 0;
  for (let at = 0; at <= first.contentEnd && headerFields.length < 4; at++) {
    if (at === first.contentEnd || source[at] === 59) { headerFields.push(Object.freeze({ start: fieldStart, end: at })); fieldStart = at + 1; }
  }
  const header = Object.freeze({ sheet: headerFields[1]!, edition: headerFields[2]!, supplier: headerFields[3]! });
  const index = Object.freeze({ sourceLength: source.length, records: Object.freeze(records), header });
  return Object.freeze({ index, read(span: VdiSourceSpan): Uint8Array {
    if (!Number.isSafeInteger(span.start) || !Number.isSafeInteger(span.end) || span.start < 0 || span.end < span.start || span.end > source.length) throw new Error("span");
    return source.slice(span.start, span.end);
  } });
}
