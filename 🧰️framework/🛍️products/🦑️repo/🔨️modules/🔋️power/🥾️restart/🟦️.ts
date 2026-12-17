import { execFile } from "node:child_process";
import { lstat, readFile } from "node:fs/promises";
import { hostname } from "node:os";
import { join } from "node:path";
import { promisify } from "node:util";
import { compileJsonSchemaSubset } from "../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import { entryDirectoryV1 } from "../../🤝️shared-worktree/🔁️replica/🥾️entry/🟦️.ts";
import schema from "./🧬️proof.schema.json" with { type: "json" };

type Ports = {
  platform: string;
  hostname(): string;
  now(): number;
  pmset(signal: AbortSignal): Promise<string>;
  commissioning(signal: AbortSignal): Promise<unknown>;
};

const validate = compileJsonSchemaSubset(schema, schema).validate;
const run = promisify(execFile);

const pmsetSetting = (text: string): string | undefined => {
  const values = text.split("\n").map(line => line.trim()).filter(line => /^autorestart(?:\s|$)/u.test(line));
  return values.length === 1 ? /^autorestart[ \t]+([01])$/u.exec(values[0] ?? "")?.[1] : undefined;
};

/** 🔌️ Binds the read-only platform checks used to verify automatic startup on restored AC; macOS `autorestart` is set by the fleet provisioning (`pmset -a autorestart 1`), never here. */
export function createRestartVerifier(ports: Ports): (signal: AbortSignal) => Promise<boolean> {
  return async signal => {
    if (signal.aborted) return false;
    try {
      if (ports.platform === "darwin") {
        const output = await ports.pmset(signal);
        return !signal.aborted && pmsetSetting(output) === "1";
      }
      if (ports.platform !== "linux" && ports.platform !== "win32") return false;
      const proof = await ports.commissioning(signal);
      if (signal.aborted || validate(proof).length > 0) return false;
      const { platform, hostname, verifiedAtMs } = proof as { platform: string; hostname: string; verifiedAtMs: number };
      return platform === ports.platform && hostname === ports.hostname() && verifiedAtMs <= ports.now();
    } catch {
      return false;
    }
  };
}

const ports: Ports = {
  platform: process.platform,
  hostname,
  now: Date.now,
  async pmset(signal) {
    const { stdout } = await run("/usr/bin/pmset", ["-g"], { encoding: "utf8", timeout: 3_000, maxBuffer: 16_384, signal });
    return stdout;
  },
  async commissioning(signal) {
    const path = join(entryDirectoryV1(), "power-restart.json");
    const file = await lstat(path);
    if (!file.isFile() || file.size > 4_096) return null;
    return JSON.parse(await readFile(path, { encoding: "utf8", signal }));
  },
};

/** 🥾️ Verifies the local host's automatic restart setting or its recorded AC restoration commissioning test. */
export const restartVerified = createRestartVerifier(ports);
