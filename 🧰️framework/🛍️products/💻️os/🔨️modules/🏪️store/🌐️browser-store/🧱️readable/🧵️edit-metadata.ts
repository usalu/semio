/** 🧾️ Measures format-two operation metadata without retaining free-form text. */

import {skipHistoryIdentityV1, skipLengthPrefixedFieldV1, type EditGrammar} from "./🧵️edit-fields.ts";

type MetadataResult = "complete" | "limit" | undefined;

function* message(targetLimit: number): EditGrammar<MetadataResult> {
  if ((yield "byte") > 3 || !(yield* skipHistoryIdentityV1())) return undefined;
  yield* skipLengthPrefixedFieldV1();
  const targets = yield "number";
  if (targets > targetLimit) return "limit";
  for (let index = 0; index < targets; index++) yield* skipLengthPrefixedFieldV1();
  const indexTag = yield "byte";
  if (indexTag === 1) {
    if ((yield "number") > 0xffff_ffff) return undefined;
  } else if (indexTag !== 0) return undefined;
  return "complete";
}

/** 🪡️ Yields the same byte, numeric and skip requests as the streaming edit grammar.
 * Dependencies and messages use the retained reader's field bound; message targets use the protocol's 100,000 bound.
 */
export function* measureHistoryEditMetadataV1(
  operations: number, hasSidecars: boolean, maximumFields: number, maximumTargets = 100_000,
): EditGrammar<MetadataResult> {
  if (!Number.isSafeInteger(operations) || operations < 0 || !Number.isSafeInteger(maximumFields) || maximumFields < 0 ||
      !Number.isSafeInteger(maximumTargets) || maximumTargets < 0) return undefined;
  if (operations > maximumFields || operations > 100_000) return "limit";
  for (let operation = 0; operation < operations; operation++) {
    const presence = yield "byte";
    if ((presence & 1) && !(yield* skipHistoryIdentityV1())) return undefined;
    const dependencies = yield "number";
    if (dependencies > maximumFields || dependencies > 100_000) return "limit";
    for (let index = 0; index < dependencies; index++) if (!(yield* skipHistoryIdentityV1())) return undefined;
    yield "wide number";
    if ((presence & 2) && !(yield* skipHistoryIdentityV1())) return undefined;
    if (presence & 4) { yield "wide number"; yield "wide number"; yield "wide number"; }
    yield "byte";
    if (presence & 8) yield 32;
    if ((presence & 16) && !(yield* skipHistoryIdentityV1())) return undefined;
    if (presence & 32) yield* skipLengthPrefixedFieldV1();
    if (presence & 64) {
      const messages = yield "number";
      if (messages > maximumFields || messages > 100_000) return "limit";
      for (let index = 0; index < messages; index++) {
        const result = yield* message(Math.min(maximumTargets, 100_000));
        if (result !== "complete") return result;
      }
    }
    if (presence & 128) {
      if (!(yield* skipHistoryIdentityV1()) || !(yield* skipHistoryIdentityV1())) return undefined;
    }
    if (hasSidecars) {
      const length = yield "number";
      if (length > 0) yield length - 1;
    }
  }
  return "complete";
}
