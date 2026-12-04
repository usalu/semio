/** 📥️ Installs acknowledgement turns in guest issuance order, including turns already issued beside a later acknowledgement. */
export async function collectUiAcknowledgementTurnsV1<T>(
  initial: T,
  limit: number,
  admit: (turn: T) => Promise<readonly T[]>,
): Promise<readonly T[]> {
  const pending = [initial];
  for (let index = 0; index < pending.length; index += 1) {
    const issued = await admit(pending[index]!);
    if (pending.length + issued.length > limit) throw Error("plugin-ui.acknowledgement-turn-limit");
    pending.push(...issued);
  }
  return pending.slice(1);
}
