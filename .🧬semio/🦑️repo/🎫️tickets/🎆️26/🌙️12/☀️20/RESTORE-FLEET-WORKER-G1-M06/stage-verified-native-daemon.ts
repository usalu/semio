import { stageNativeDaemonAfterInstallV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/📥️installation/🟦️.ts";
import { createHash } from "node:crypto";
import { constants } from "node:fs";
import { copyFile, lstat, readFile } from "node:fs/promises";
import { homedir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const workspace = process.cwd();
const stage = join(dirname(fileURLToPath(import.meta.url)), "🗑️generated");
const state = join(homedir(), ".local/share/semio/repo");
const entry = join(homedir(), "Library/Application Support/semio/fleet/entry");
const current = JSON.parse(await readFile(join(state, "current.json"), "utf8"));
if (!/^[a-f0-9]{64}$/.test(current.generation)) throw Error("Managed active generation required");
const base = join(state, "g", current.generation);
const binary = join(base, "repo");
const pair = JSON.parse(await readFile(join(base, "pair.json"), "utf8"));
const receiptBytes = await readFile(join(base, "release-source.json"));
const receipt = JSON.parse(receiptBytes.toString("utf8"));
const digest = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");
if (current.mode !== "release" || pair.platform !== "darwin" || pair.release !== digest(receiptBytes) || pair.frontend !== receipt.binary?.sha256 || pair.frontend !== digest(await readFile(binary)) || receipt.dispatcher?.sha256 !== digest(await readFile(join(base, "repo-dispatch")))) throw Error("Exact active release pair required");
const entryRecord = JSON.parse(await readFile(join(entry, "entry.json"), "utf8"));
if (resolve(entryRecord.worktree) !== workspace || !(await lstat(".cache/f/boot/rebaseline.json")).isFile()) throw Error("Managed receive-only entry required");
const previous = join(entry, "native/repo");
const old = digest(await readFile(previous));
if (old === pair.frontend) { console.log("The verified daemon is already staged."); }
else {
  const saved = join(stage, "daemon-before-install");
  if (old !== "b39454b64376090b24a88978446bf9127c9fbf0cead60279c4c986d41c90d6af") throw Error("Existing daemon changed before staging");
  await copyFile(previous, saved, constants.COPYFILE_EXCL | constants.COPYFILE_FICLONE);
  if (digest(await readFile(saved)) !== old || digest(await readFile(previous)) !== old) throw Error("Daemon backup does not match the previous binary");
  if (!await stageNativeDaemonAfterInstallV1(binary, workspace, process.env, console.log)) throw Error("Verified local daemon staging was refused");
  if (digest(await readFile(previous)) !== pair.frontend) throw Error("New daemon does not match the active release");
}
