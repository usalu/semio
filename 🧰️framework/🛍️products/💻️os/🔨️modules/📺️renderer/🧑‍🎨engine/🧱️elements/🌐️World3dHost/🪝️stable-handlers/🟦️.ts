/** 🪝️ Callbacks that keep their identity and hold nothing of the render they came from. A 3D node keeps the props of the render it mounted in; a callback made there would keep that render's whole scene alive, once per object.
 * @see https://v8.dev/blog/v8-release-72#javascript-closures */
import { useLayoutEffect, useMemo, useRef } from "../../⚛️react-port/🟦️.ts";

type Handlers = Readonly<Record<string, ((...args: never[]) => unknown) | undefined>>;

function forwardersV1<Current extends Handlers>(latest: { readonly current: Current }, present: readonly string[]): Current {
  return Object.fromEntries(present.map((name) => [name, (...args: never[]) => latest.current[name]?.(...args)])) as Current;
}

/** 📌️ One forwarder per handler that is set, calling the newest one; a name whose handler is `undefined` stays `undefined`. */
export function useStableHandlersV1<Current extends Handlers>(handlers: Current): Current {
  const latest = useRef(handlers);
  useLayoutEffect(() => void (latest.current = handlers));
  const present = Object.keys(handlers).filter((name) => handlers[name] !== undefined);
  const key = present.join(" ");
  return useMemo(() => forwardersV1<Current>(latest, key.split(" ")), [key]);
}
