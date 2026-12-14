/** 📦️ Validates the produced WASM package and carries its physical recheck to the publication commit. */
export async function validateAndPublishWasmV1<T>(
  consume: () => Promise<T>,
  recheck: () => Promise<void>,
  publish: (beforeCommit: () => Promise<void>) => Promise<void>,
): Promise<T> {
  const value = await consume();
  await recheck();
  await publish(recheck);
  await recheck();
  return value;
}
