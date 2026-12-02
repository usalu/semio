#!/usr/bin/env repo
import { closeSync, existsSync, mkdirSync, openSync, readdirSync } from "node:fs";
import { join, relative } from "node:path";
import { root, startSweepCommand } from "./guarded-play.ts";

const artifacts = join(root, "✏️s/🔌️plugins/📕️norm/🗿️artifacts");
const manifests = new Map(readdirSync(artifacts, { withFileTypes: true }).filter(entry => entry.isDirectory()).flatMap(entry => {
  const id = entry.name.match(/(?:din|en|iso|vdi)\d+$/u)?.[0];
  const path = join(artifacts, entry.name, "Cargo.toml");
  return id && existsSync(path) ? [[id, path] as const] : [];
}));
const args = process.argv.slice(2);
if (args[0] === "--list" && args.length !== 1) throw Error("--list accepts no workspace IDs");
const selection = args.length && args[0] !== "--list" ? args : [...manifests.keys()].sort();
if (new Set(selection).size !== selection.length || selection.some(id => !manifests.has(id))) {
  throw Error("Pass distinct nested Norm workspace IDs");
}

if (args[0] === "--list") {
  for (const id of selection) console.log(id, manifests.get(id));
} else {
  const output = join(import.meta.dirname, "🗑️generated");
  mkdirSync(output, { recursive: true });
  const controller = new AbortController();
  const { signal } = controller;
  const abort = () => controller.abort();
  process.once("SIGINT", abort);
  process.once("SIGTERM", abort);
  try {
    for (const id of selection) {
      signal.throwIfAborted();
      const log = openSync(join(output, `codex-dec2-nested-${id}.log`), "w");
      try {
        const command = startSweepCommand(["repo", "cargo", "--store=shared", "--configuration=prototype", "--parallelism=1",
          "--", "test", "--workspace", "--no-fail-fast", "--locked", "--manifest-path", relative(root, manifests.get(id)!)],
        signal, { cwd: root, env: process.env, stdio: ["ignore", log, log], windowsHide: true });
        const status = await command.exit;
        signal.throwIfAborted();
        console.log(`${id} exit=${status}`);
        if (status !== 0) process.exitCode = 1;
      } finally { closeSync(log); }
    }
  } catch (error) {
    if (!signal.aborted) throw error;
    process.exitCode = 130;
  } finally {
    process.removeListener("SIGINT", abort);
    process.removeListener("SIGTERM", abort);
  }
}
