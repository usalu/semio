import { writeFileSync, readFileSync } from "node:fs";
import { createHash } from "node:crypto";
import { openOwnerHarnessV1 } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🔬️owner-harness/🟨️.mjs";
import { exportProjectRecordV1 } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/👁️observation/🟨️.mjs";
import { withBuildGraphStagingV1 } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️inputs/💾️storage/🟨️.mjs";
import * as service from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/📦️project-nodes/🏊️project-farm/👷️service/🟨️.mjs";
import { join } from "node:path";
const [workspaceRoot, out, mode, ...roots] = process.argv.slice(2);
const harness = await openOwnerHarnessV1({ workspaceRoot, late: mode === "late" });
const result = {};
try {
  for (const root of roots) {
    let r; try { r = await harness.infer(root); } catch (error) { result[root] = { error: String(error.message).slice(0, 200) }; process.stderr.write(root + " failed " + error.message.slice(0, 120) + "\n"); continue; }
    const json = JSON.parse(readFileSync(join(workspaceRoot, root, "📋️project.json"), "utf8"));
    result[root] = { name: r.name, wall: r.wallMilliseconds };
    const cache = join(service.stagingDirectoryV1(), "inference", "np");
    const { readdirSync } = await import("node:fs");
    for (const file of readdirSync(cache)) {
      const record = withBuildGraphStagingV1({ root: service.stagingDirectoryV1() }, () => exportProjectRecordV1(join(cache, file)));
      if (!record) continue;
      const project = JSON.parse(record.image);
      if (project.name === r.name) result[root].project = project;
    }
    process.stderr.write(root + " " + r.wallMilliseconds + "ms\n");
  }
} finally { harness.close(); }
writeFileSync(out, JSON.stringify(result, null, 1));
