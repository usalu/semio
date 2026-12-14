import { buildDirectoryIndexV1, refreshDirectoryIndexV1 } from "../🟨️.mjs";

/** 🤝️ The one index of a slice that every consumer shares: the first `get` starts the one walk, every later or concurrent `get` waits for the same promise, a change feed (`note`) is applied after the build that is running and makes the next `get` answer the updated index (a gap rebuilds it), and a consumer that gives up (its signal aborts) stops waiting without cancelling the build of the others. `close` cancels the build and refuses later asks.
 * @see ../🧪️tests/🟦️.ts */
export function sharedDirectoryIndexV1({ root, descend, readDirectory, progress }) {
  const control = new AbortController();
  let current, chain, closed = false;
  const options = () => ({ root, descend, readDirectory, signal: control.signal, progress });
  const ensure = () => { current ??= buildDirectoryIndexV1(options()); return current; };
  const waiting = (promise, signal) => signal === undefined ? promise : new Promise((resolve, reject) => {
    signal.throwIfAborted();
    const stop = () => reject(signal.reason ?? new DOMException("Aborted", "AbortError"));
    signal.addEventListener("abort", stop, { once: true });
    promise.then(resolve, reject).finally(() => signal.removeEventListener("abort", stop));
  });
  return Object.freeze({
    get: ({ signal } = {}) => { if (closed) return Promise.reject(new Error("The directory index is closed")); return waiting(ensure(), signal); },
    note: change => {
      if (closed || current === undefined) return;
      const before = current;
      current = before.then(index => refreshDirectoryIndexV1(index, change, { readDirectory, signal: control.signal, progress }));
      current.catch(() => { if (current !== undefined) current = undefined; });
      chain = current;
    },
    settled: () => chain ?? current,
    close: () => { closed = true; control.abort(); current = undefined; },
  });
}
