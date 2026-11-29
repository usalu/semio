/** ⛓️ Key presses of one shell dispatch one after another in press order: a held or fast-repeated key chains each command on the document the previous one published. The chain waits for the predecessor's settle and never gives up on it, so a stuck predecessor is a visible defect rather than a masked one; cancelling keys stay outside the chain. */
export function createKeyChainV1(): (run: () => Promise<unknown>) => Promise<unknown> {
  let chain: Promise<unknown> = Promise.resolve();
  return run => {
    const turn = chain.then(run, run);
    chain = turn.catch(() => undefined);
    return turn;
  };
}
