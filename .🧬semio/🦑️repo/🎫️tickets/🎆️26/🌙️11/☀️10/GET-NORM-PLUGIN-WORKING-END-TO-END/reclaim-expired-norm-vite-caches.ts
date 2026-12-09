#!/usr/bin/env repo
import { readdir, lstat, rename, rm } from "node:fs/promises";
import { createConnection } from "node:net";
import { randomUUID } from "node:crypto";
import { join, resolve } from "node:path";
import { repositoryCachePartitionRootDataV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/💾️storage/🟦️.ts";

const root = resolve(import.meta.dirname, "../../../../../../..");
const cache = join(repositoryCachePartitionRootDataV1(root, "products"), "vite");
const retiredPorts = new Set([6034, 6035, 6036, 6037, 6038, 6039, 6040, 6041, 6043, 6047]);
const oldestEligible = Date.now() - 2 * 24 * 60 * 60 * 1000;

/** 🔌️ A port is busy unless the local kernel confirms that nobody is listening. */
async function portIsIdle(port: number): Promise<boolean> {
  return new Promise(resolve => {
    const socket = createConnection({ host: "127.0.0.1", port, timeout: 500 });
    const finish = (idle: boolean) => { socket.destroy(); resolve(idle); };
    socket.once("connect", () => finish(false));
    socket.once("timeout", () => finish(false));
    socket.once("error", (error: NodeJS.ErrnoException) => finish(error.code === "ECONNREFUSED"));
  });
}

for (const name of await readdir(cache)) {
  const port = Number(/^play-standards-native-(\d+)$/u.exec(name)?.[1]);
  if (!retiredPorts.has(port) || !await portIsIdle(port)) continue;
  const source = join(cache, name);
  const info = await lstat(source);
  if (!info.isDirectory() || info.isSymbolicLink() || info.mtimeMs >= oldestEligible) continue;
  const retired = join(cache, ".retired-norm-" + randomUUID());
  await rename(source, retired);
  await rm(retired, { recursive: true, force: true });
  console.log(`Collected expired Vite cache ${name}`);
}
