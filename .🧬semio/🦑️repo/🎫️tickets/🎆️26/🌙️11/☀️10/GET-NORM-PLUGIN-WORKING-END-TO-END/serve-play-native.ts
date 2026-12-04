#!/usr/bin/env repo
import {resolve,join} from "node:path";
import {once} from "node:events";
import {existsSync,writeFileSync} from "node:fs";
import {setTimeout as wait} from "node:timers/promises";
import {createServer} from "vite";
const root = resolve(import.meta.dirname, "../../../../../../..");
const play = join(root, "🏢️semio-tech/🎡️play");
const port = Number(process.env.SEMIO_TECH_PLAY_PORT ?? "6034");
Object.assign(process.env, {
  SEMIO_TECH_PLAY_SCOPE:process.env.SEMIO_TECH_PLAY_SCOPE ?? "standards", SEMIO_TECH_PLAY_FROZEN:"true", SEMIO_BUILD_MODE:"prototype",
  SEMIO_VITE_CACHE_DIRECTORY:join(root, ".cache/b/p/m/vite", "play-standards-native-" + port)
});
const sourceRoot = process.env.NORM_PLAY_REPLAY_SOURCE;
const controller = new AbortController();
const cancel = () => controller.abort();
process.once("SIGTERM", cancel);
process.once("SIGINT", cancel);
const supervised = process.env.NORM_PLAY_SUPERVISED === "1";
if (supervised) {
  process.stdin.once("end", cancel);
  process.stdin.resume();
}
const {signal} = controller;
let server: Awaited<ReturnType<typeof createServer>> | undefined;
let restore: Awaited<ReturnType<typeof import("./stage-norm-play-replay.ts").stageNormPlayReplay>> | undefined;
try {
  const ready = process.env.NORM_PLAY_HANDOFF_READY, release = process.env.NORM_PLAY_HANDOFF_RELEASE;
  if (ready !== undefined || release !== undefined) {
    if (!ready || !release) throw Error("The preview handoff needs both marker paths");
    writeFileSync(ready, String(process.pid), {flag:"wx"});
    while (!existsSync(release)) await wait(250, undefined, {signal});
  }
  if (sourceRoot) restore = await (await import("./stage-norm-play-replay.ts")).stageNormPlayReplay(sourceRoot, port, signal);
  signal.throwIfAborted();
  const configFile = join(play, "🏗️builder/🌐️vite/🟦️.ts");
  const config = restore ? await (await import(configFile)).playViteConfig(restore)({ command: "serve", mode: "prototype" }) : undefined;
  server = await createServer({
    ...(config ? { ...config, configFile: false } : { configFile }),
    mode:"prototype", root:play, configLoader:"native", dev:{preTransformRequests:false},
    server:{...config?.server, host:"127.0.0.1",port,strictPort:true,preTransformRequests:false},
  });
  if (restore) {
    const closeServer = server.close.bind(server);
    const release = restore.close;
    let closing: Promise<void> | undefined;
    server.close = () => closing ??= closeServer().finally(release);
  }
  signal.throwIfAborted();
  await server.listen();
  server.printUrls();
  await once(server.httpServer!, "close", {signal});
} catch (error) {
  if (!signal.aborted) throw error;
} finally {
  process.removeListener("SIGTERM", cancel);
  process.removeListener("SIGINT", cancel);
  if (supervised) {
    process.stdin.removeListener("end", cancel);
    process.stdin.pause();
  }
  if (server) await server.close();
  else await restore?.close();
}
