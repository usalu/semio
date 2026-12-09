import {withLazyEngineServiceV1} from "../../../../../../../💻️os/🔨️modules/🧑‍💻dev/🔌️vite-plugins/🕸️lazy-engine/🌐️service/🟦️.ts";
import { refuseDevV1 } from "../../📖️texts/🟦️.ts";

/** 🔐️ Retains one lazily opened resource through its owning callback. */
export async function withLazyRetainedV1<T, R>(open: (use: (value: T) => Promise<void>) => Promise<void>, body: (owner: Readonly<{get(): Promise<T>}>) => Promise<R>): Promise<R> {
  let closing = false, flight: Promise<T> | undefined, held: Promise<void> | undefined, release!: () => void;
  const stop = new Promise<void>(resolve => { release = resolve; });
  const owner = Object.freeze({get(): Promise<T> {
    if (closing) return Promise.reject(refuseDevV1("failed","playground.lazy-resource-owner-closed"));
    if (flight) return flight;
    let accept!: (value: T) => void, refuse!: (error: unknown) => void, accepted = false;
    const ready = new Promise<T>((resolve, reject) => { accept = resolve; refuse = reject; });
    flight = ready;
    const task = Promise.resolve().then(() => open(async value => {
      if (closing) throw refuseDevV1("failed","playground.lazy-resource-owner-closed");
      if (accepted) throw refuseDevV1("invalid","playground.one-retained-resource-required");
      accepted = true;
      accept(value);
      await stop;
    }));
    held = task;
    void task.then(() => { if (!accepted) refuse(refuseDevV1("invalid","playground.retained-resource-was-not-opened")); }, error => { if (!accepted) refuse(error); });
    void ready.catch(() => { if (flight === ready) { flight = undefined; if (held === task) held = undefined; } });
    return ready;
  }});
  let result: R | undefined, success = false;
  const errors: unknown[] = [];
  try { result = await body(owner); success = true; } catch (error) { errors.push(error); }
  finally {
    closing = true;
    release();
    if (held) try { await held; } catch (error) { if (!errors.includes(error)) errors.push(error); }
  }
  if (errors.length > 1) throw new AggregateError(errors, "Lazy resource body and settlement failed");
  if (errors.length) throw errors[0];
  if (!success) throw refuseDevV1("invalid","playground.lazy-resource-body-did-not-settle");
  return result as R;
}

/** 🏭️ Produces before opening one shared retained publication for the listener lifetime. */
export function withLazyProducerServiceV1<T, R>(produce: (signal: AbortSignal) => Promise<void>, retain: (use: (value: T) => Promise<void>) => Promise<void>, read: <V>(token: T, name: string, signal: AbortSignal, use: (file: Readonly<{bytes: number; read(signal: AbortSignal, send: (chunk: Uint8Array) => Promise<void>): Promise<void>}>) => Promise<V>) => Promise<V>, body: (channel: Readonly<{name: string; endpoint: string; secret: string}>) => Promise<R>): Promise<R> {
  const stop = new AbortController();
  return withLazyRetainedV1<T, R>(async use => {
    await produce(stop.signal);
    await retain(use);
  }, owner => withLazyEngineServiceV1(async (name, signal, use) => read(await owner.get(), name, signal, use), async channel => {
    try { return await body(channel); }
    finally { stop.abort(refuseDevV1("failed","playground.lazy-engine-service-stopped")); }
  }));
}
