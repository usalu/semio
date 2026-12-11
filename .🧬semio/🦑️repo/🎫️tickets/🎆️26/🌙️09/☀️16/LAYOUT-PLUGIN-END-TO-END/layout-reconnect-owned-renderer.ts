/** 🧊️ Owns a WGPU listener until its verified reconnect candidate settles. */
import { createServer } from "node:net";
import { join } from "node:path";
import { withOwnedCommandChannelV1, readOwnedCommandChannelLineV1, readOwnedCommandChannelTerminalV1, closeOwnedCommandChannelV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🎛️owned-execution/📥️capture/🟦️.ts";
import { withRequestedIssuedResourceControlV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import type { ResourceLeaseControl } from "@semio-tech/process/leases";

async function freePort(): Promise<number> {
  const server = createServer();
  await new Promise<void>((resolve, reject) => server.once("error", reject).listen(0, "127.0.0.1", resolve));
  const address = server.address();
  if (!address || typeof address === "string") throw Error("A loopback port is required");
  const port = address.port;
  await new Promise<void>((resolve, reject) => server.close(error => error ? reject(error) : resolve()));
  return port;
}

export async function withOwnedLayoutRenderer<T>(root: string, ticket: string, control: ResourceLeaseControl, consume: (url: string, signal: AbortSignal) => Promise<T>): Promise<T> {
  const port = await freePort();
  const url = "http://127.0.0.1:" + port + "/?plugin=layout";
  const marker = "WGPU browser ready: " + url;
  const wrapper = join(ticket, "serve-existing-layout-wgpu.ts");
  return withOwnedReadyCommand(root, control, wrapper, { ...process.env, S_OS_PORT: String(port) }, marker, signal => consume(url, signal));
}

/** 🔌️ Holds the exact child that emitted a bounded readiness marker. */
export async function withOwnedReadyCommand<T>(root: string, control: ResourceLeaseControl, wrapper: string, env: NodeJS.ProcessEnv, marker: string, consume: (signal: AbortSignal) => Promise<T>): Promise<T> {
  const result = await withRequestedIssuedResourceControlV1(control, 3600000, bounded => withOwnedCommandChannelV1("bun", [wrapper], root, { control: bounded, env, output: { maximumBytes: 1048576, maximumLines: 10000, overflow: "elide" } }, async channel => {
    if (!channel.pid) throw Error("Owned WGPU renderer has no process identity");
    const exited = readOwnedCommandChannelTerminalV1(channel).then(() => { throw Error("Owned WGPU renderer exited"); });
    void exited.catch(() => {});
    let timer: ReturnType<typeof setTimeout> | undefined;
    const stop = new AbortController();
    let task: Promise<T> | undefined;
    try {
      const ready = (async () => {
        for (;;) {
          const line = await readOwnedCommandChannelLineV1(channel);
          if (line === null) throw Error("Owned WGPU renderer exited before readiness");
          if (line === marker) return;
        }
      })();
      const timeout = new Promise<never>((_, reject) => { timer = setTimeout(() => reject(Error("Owned WGPU renderer readiness timed out")), 180000); });
      try { await Promise.race([ready, exited, timeout]); } finally { if (timer) clearTimeout(timer); }
      console.log("Owned WGPU renderer ready (pid " + channel.pid + ")");
      task = consume(stop.signal);
      return await Promise.race([task, exited]);
    } finally {
      stop.abort();
      if (task) await task.catch(() => undefined);
      await closeOwnedCommandChannelV1(channel);
    }
  }));
  return result.value;
}
