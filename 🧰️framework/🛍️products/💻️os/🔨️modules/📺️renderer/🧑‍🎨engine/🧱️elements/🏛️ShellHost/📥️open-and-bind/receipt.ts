import type { InputOutcomeV1 } from "../🎯️input-ledger/🟦️.ts";

/** 🧾️ Requires the asking editor's bind command to settle as applied. */
export async function dispatchNaturalBindV1<TOwner>(
  owner: TOwner,
  action: string,
  args: Readonly<{ value: string }>,
  dispatch: (owner: TOwner, action: string, args: Readonly<{ value: string }>) => Promise<InputOutcomeV1>,
): Promise<void> {
  const outcome = await dispatch(owner, action, args);
  if (outcome.kind === "refused") throw new Error(`natural-file.bind-refused: ${outcome.reason}`);
  if (outcome.kind === "superseded") throw new Error("natural-file.bind-superseded");
}
