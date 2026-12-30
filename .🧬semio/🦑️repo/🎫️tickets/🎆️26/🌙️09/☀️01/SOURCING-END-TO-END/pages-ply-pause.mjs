/** ⏸️ Holds one exact fixture transfer while leaving all other workers untouched. */
export function installPlyTransferPause(expected) {
  const prototype = Worker.prototype, post = prototype.postMessage, terminate = prototype.terminate;
  const wanted = Uint8Array.from(expected);
  const urls = new WeakMap();
  const NativeWorker = globalThis.Worker;
  globalThis.Worker = new Proxy(NativeWorker, { construct(target, args, newTarget) {
    const worker = Reflect.construct(target, args, newTarget);
    urls.set(worker, new URL(String(args[0]), location.href).href);
    return worker;
  } });
  let held, retired = false, consumed = false;
  prototype.postMessage = function (message, transfer) {
    if (!consumed && message instanceof ArrayBuffer && message.byteLength === wanted.length &&
        transfer?.length === 1 && transfer[0] === message && new Uint8Array(message).every((byte, index) => byte === wanted[index])) {
      consumed = true;
      held = this;
      return;
    }
    return post.call(this, message, transfer);
  };
  prototype.terminate = function () {
    if (this === held) retired = true;
    return terminate.call(this);
  };
  globalThis.__pagesPlyPause = () => ({ held: consumed, retired, url: held ? urls.get(held) : undefined });
}
