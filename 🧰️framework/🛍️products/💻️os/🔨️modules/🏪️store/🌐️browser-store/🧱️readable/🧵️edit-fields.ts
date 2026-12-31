/** 🪡️ Shared field requests for the saved edit and its metadata. */
export type EditRead = "byte" | "number" | "wide number" | number;
export type EditGrammar<T> = Generator<EditRead, T, number>;

export function* skipLengthPrefixedFieldV1(): EditGrammar<void> {
  const length = yield "number";
  yield length;
}

export function* skipHistoryIdentityV1(): EditGrammar<boolean> {
  const tag = yield "byte";
  if (tag === 0) yield* skipLengthPrefixedFieldV1();
  else if (tag === 1 || tag === 2 || tag === 3) {
    yield "number";
    if (tag === 2) yield 16;
  } else return false;
  return true;
}
