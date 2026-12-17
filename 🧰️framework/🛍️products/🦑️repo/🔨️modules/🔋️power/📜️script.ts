#!/usr/bin/env repo
import { join } from "node:path";
import { homedir } from "node:os";
import { readFile, mkdir, rename, writeFile, lstat } from "node:fs/promises";
import { isMainModuleV1, onTerminationV1 } from "../../../../📦️packages/🟦️typescript/⚙️runtime/🏁️main/🟦️.ts";
import { calibration } from "./📈️calibration/🟦️.ts";
import { inventory, authority } from "./🟦️.ts";
import { configureRestore } from "./🔌️shelly/🟦️.ts";

export function freshness(row: { at: number; watts: number | null } | undefined, now: number) {
  if (!row || !Number.isFinite(row.watts)) return "unavailable";
  return Number.isSafeInteger(row.at) && row.at <= now && now - row.at <= 45000 ? "online" : "stale";
}

async function run([command, target]: string[], signal: AbortSignal) {
  const read = async (path: string) => JSON.parse(await readFile(path, { encoding: "utf8", signal }));
  const { storeRoot, originId } = await read(join(process.env.SEMIO_WORKSPACE_ROOT ?? process.cwd(), ".cache", "f", "machine.json"));
  const root = join(storeRoot, "v1", "fleet", "power");
  const config = inventory(await read(join(root, "inventory.json")));
  if (command === "calibrate" && config.observers.includes(target!)) return calibration(storeRoot, target!, Date.now());
  if (command === "status") {
    const now = Date.now();
    const observers = await Promise.all(
      config.observers.map(async (observer) => {
        const snapshot = await read(join(root, observer + ".json")).catch(() => null);
        return {
          observer,
          outlets: config.outlets.map((o) => {
            const key = o.id + "." + o.channel;
            const row = snapshot?.observer === observer ? snapshot.outlets?.[key] : undefined;
            return {
              key,
              name: o.name,
              at: row?.at,
              health: freshness(row, now),
              on: row?.on,
              watts: row?.watts,
              safe: row?.safe,
              target: row?.target,
              status: row?.status,
            };
          }),
        };
      }),
    );
    return { now, observers };
  }
  if (!target || !/^g[0-9]+-m[0-9]+$/.test(target) || target.split("-")[0] !== originId.split("-")[0])
    throw Error("Invalid target / Ungültiges Ziel");
  const directory = join(root, "maintenance"),
    marker = join(directory, target);
  if (command === "hold") {
    await mkdir(directory, { recursive: true });
    await writeFile(marker, JSON.stringify({ originId, at: Date.now() }), { flag: "wx", mode: 0o600, signal });
  } else if (command === "release") {
    if ((await read(marker)).originId !== originId) throw Error("Different maintenance owner / Andere Wartungszuständigkeit");
    await rename(marker, marker + "." + Date.now() + ".released");
  } else if (command === "commission") {
    await lstat(marker);
    const local = await authority(join(homedir(), ".config", "semio", "power.json"), config, originId);
    const binding = local.bindings.find((b) => b.target === target);
    if (!binding || !binding.name || !config.observers.includes(originId) || target === originId)
      throw Error("No verified binding / Keine geprüfte Zuordnung");
    await configureRestore({ ...binding, name: binding.name, password: local.passwords[binding.id]! }, signal);
  } else throw Error("status | calibrate <observer> | hold | release | commission <target>");
  return { command, target, originId };
}
if (isMainModuleV1(import.meta.url)) {
  const abort = new AbortController(),
    stop = onTerminationV1(() => abort.abort());
  try {
    console.log(JSON.stringify(await run(process.argv.slice(2), abort.signal)));
  } catch {
    console.error("Power operation failed / Stromvorgang fehlgeschlagen");
    process.exitCode = 1;
  } finally {
    stop();
  }
}
