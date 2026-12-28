/** ⛓️ Key presses of one shell dispatch one after another in press order: a held or fast-repeated key chains each command on the document the previous one published. The chain waits for the predecessor's settle and never gives up on it, so a stuck predecessor is a visible defect rather than a masked one; cancelling keys stay outside the chain. */
import type { InputBarrierV1 } from "../../🚦️input-order/🟦️.ts";

export function createKeyChainV1(): (run: () => Promise<unknown>) => Promise<unknown> {
  let chain: Promise<unknown> = Promise.resolve();
  return run => {
    const turn = chain.then(run, run);
    chain = turn.catch(() => undefined);
    return turn;
  };
}

/** 🪢 Orders this shell’s keyboard actions and holds its subsequent input until they settle. */
export function createShellKeyChainV1(barrier: InputBarrierV1): (run: () => Promise<unknown>) => Promise<unknown> {
  const chain = createKeyChainV1();
  return (run) => barrier.until(chain(run));
}
