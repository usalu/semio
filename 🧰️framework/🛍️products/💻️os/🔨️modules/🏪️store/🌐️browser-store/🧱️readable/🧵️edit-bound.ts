/** 🧵️ Measures operation vectors without retaining their payload bytes. */
import {measureHistoryEditMetadataV1} from "./🧵️edit-metadata.ts";
import {skipHistoryIdentityV1, skipLengthPrefixedFieldV1, type EditGrammar} from "./🧵️edit-fields.ts";


type EditOperationMeasurement = Readonly<{exceeds: boolean}>;
type EditMeasurementKind = "complete" | "limit";

function* timestamp(): EditGrammar<boolean> {
  const tag = yield "byte";
  if (tag === 0) yield* skipLengthPrefixedFieldV1();
  else if (tag === 1 || tag === 2) yield "wide number";
  else return false;
  return true;
}

function* vector(limit: number): EditGrammar<number | "limit" | undefined> {
  const count = yield "number";
  if (count > limit) return "limit";
  for (let index = 0; index < count; index++) {
    const flags = yield "byte";
    if (flags !== 1 && flags !== 2 && flags !== 3) return undefined;
    if (flags & 1) yield* skipLengthPrefixedFieldV1();
    if (flags & 2) yield* skipLengthPrefixedFieldV1();
  }
  return count;
}

function* editGrammar(limit: number): EditGrammar<EditMeasurementKind | undefined> {
  if ((yield "byte") !== 2) return undefined;
  const presence = yield "byte";
  if ((presence & 8) || ((presence & 4) && !(presence & 16))) return undefined;
  if (!(yield* skipHistoryIdentityV1()) || !(yield* timestamp())) return undefined;
  if ((presence & 1) && !(yield* skipHistoryIdentityV1())) return undefined;
  if ((presence & 2) && !(yield* timestamp())) return undefined;
  if (presence & 64) yield* skipLengthPrefixedFieldV1();
  if (presence & 128) yield* skipLengthPrefixedFieldV1();
  const line = yield "byte";
  if (line === 1) yield* skipLengthPrefixedFieldV1();
  else if (line !== 0) return undefined;
  const forward = yield* vector(limit);
  if (forward === undefined) return undefined;
  if (forward === "limit") return "limit";
  if (presence & 32) {
    const inverse = yield* vector(limit);
    if (inverse === undefined || inverse === "limit") return inverse;
  }
  return (presence & 16) ? yield* measureHistoryEditMetadataV1(forward, (presence & 4) !== 0, limit) : "complete";
}

/** 🪡️ Consumes one edit over arbitrary chunk boundaries, retaining only the grammar frontier. */
export function createHistoryEditMeasurementV1(limit: number) {
  const grammar = editGrammar(limit);
  let request = grammar.next(), received = 0, consumed = 0, skipped = 0, value = 0, shift = 0;
  let invalid = false;
  return {
    write(chunk: Uint8Array): void {
      received += chunk.length;
      let at = 0;
      while (!invalid && !request.done && (at < chunk.length || request.value === 0)) {
        const demand = request.value;
        if (typeof demand === "number") {
          const length = Math.min(demand - skipped, chunk.length - at);
          skipped += length;
          at += length;
          consumed += length;
          if (skipped === demand) {
            skipped = 0;
            request = grammar.next(0);
          }
          continue;
        }
        const byte = chunk[at++]!;
        consumed++;
        if (demand === "byte") {
          request = grammar.next(byte);
          continue;
        }
        if (shift === 63 && byte > 1) { invalid = true; break; }
        if (demand === "number") {
          value += (byte & 127) * 2 ** shift;
          if (!Number.isSafeInteger(value)) { invalid = true; break; }
        }
        if (byte & 128) shift += 7;
        else {
          request = grammar.next(value);
          shift = 0;
          value = 0;
        }
      }
    },
    finish(): EditOperationMeasurement | undefined {
      if (invalid || !request.done) return undefined;
      if (request.value === "limit") return {exceeds: true};
      return request.value === "complete" && consumed === received ? {exceeds: false} : undefined;
    },
  };
}

export function measureHistoryEditOperationsV1(payload: Uint8Array, limit: number): EditOperationMeasurement | undefined {
  const measurement = createHistoryEditMeasurementV1(limit);
  measurement.write(payload);
  return measurement.finish();
}
