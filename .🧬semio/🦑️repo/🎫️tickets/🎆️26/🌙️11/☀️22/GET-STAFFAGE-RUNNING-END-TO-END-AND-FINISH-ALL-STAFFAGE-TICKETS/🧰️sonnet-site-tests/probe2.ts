import { mkdtempSync, realpathSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { build } from "vite";
import { uiNoBrowserExternalBuildPlugin } from "../../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🛠️build-tooling/🟦️.ts";
const d = realpathSync(mkdtempSync(join(tmpdir(), "x-")));
writeFileSync(join(d, "entry.js"), 'import { createHash } from "node:crypto";\nimport { readFile } from "node:fs/promises";\nglobalThis.r = [createHash, readFile];\n');
try { await build({ configFile: false, envFile: false, root: d, logLevel: "silent", plugins: [uiNoBrowserExternalBuildPlugin() as never], build: { write: false, rollupOptions: { input: join(d, "entry.js") } } }); console.log("no failure"); } catch (e) { console.log(JSON.stringify((e as Error).message)); }
