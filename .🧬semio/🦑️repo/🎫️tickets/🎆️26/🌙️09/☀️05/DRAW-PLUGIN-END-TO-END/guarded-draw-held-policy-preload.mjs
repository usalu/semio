import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";

const script = fileURLToPath(new URL("./stage-guarded-draw-activation-dec12.py", import.meta.url));
const body = flag => {
    const result = spawnSync(process.env.DRAW_PYTHON ?? "python3", [script, flag], { encoding: "utf8" });
    assert.equal(result.status, 0, result.stderr);
    return result.stdout;
};
Bun.plugin({ name: "Guarded Draw held policy", setup(builder) {
    builder.onLoad({ filter: /📸️prepared\/🧬️held-policy\.json$/u }, () => ({ contents: "export default " + body("--policy"), loader: "js" }));
} });
