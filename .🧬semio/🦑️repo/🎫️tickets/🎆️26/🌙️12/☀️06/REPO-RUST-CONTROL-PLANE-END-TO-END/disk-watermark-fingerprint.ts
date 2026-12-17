import { readdirSync, statSync } from "node:fs";
import { measureDiskCollectableV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/🔌️real/🟦️.ts";
import { DISK_WATERMARK_POLICY_V1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/🟦️.ts";

const stats = new Map<string, unknown>();
const workspace = process.cwd();
const fingerprint = measureDiskCollectableV1(workspace, "hard", "worker", DISK_WATERMARK_POLICY_V1, {
  stat: (directory) => {
    try {
      const row = { mtimeMs: statSync(directory).mtimeMs, entries: readdirSync(directory).length };
      stats.set(directory, row);
      return row;
    } catch (error) {
      const code = (error as NodeJS.ErrnoException).code;
      stats.set(directory, code);
      return code === "ENOENT" ? null : undefined;
    }
  },
});
process.stdout.write(JSON.stringify({ fingerprint, stats: Object.fromEntries(stats) }) + "\n");
