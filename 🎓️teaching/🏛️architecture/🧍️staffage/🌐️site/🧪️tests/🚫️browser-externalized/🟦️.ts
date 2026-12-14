/** 🚫️ Subject of the browser-externalized guard: the build plugin that fails a build whose browser code reaches a Node built-in module; the oracle is the warning Vite prints for the same build.
 *
 * @see ./🥒️.feature — the scenarios
 * @see ../../../../../../🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🛠️build-tooling/🟦️.ts — the plugin
 * @see https://vite.dev/guide/troubleshooting.html#module-externalized-for-browser-compatibility — the warning
 */
import { mkdtempSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, relative } from "node:path";
import { build, type PluginOption } from "vite";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { uiNoBrowserExternalBuildPlugin } from "../../../../../../🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🛠️build-tooling/🟦️.ts";

const VITE_WARNING = /Module "([^"]+)" has been externalized for browser compatibility, imported by "([^"]+)"/gu;
const GUARD_FAILURE = /^ {2}(\S+) imported by (.+)$/gmu;

async function bundled(source: string, guarded: boolean): Promise<{ failed: boolean; pairs: { module: string; importer: string }[] }> {
  const directory = realpathSync(mkdtempSync(join(tmpdir(), "staffage-externalized-")));
  try {
    writeFileSync(join(directory, "local.js"), "export const local = 1;\n");
    writeFileSync(join(directory, "entry.js"), source);
    const logged: string[] = [];
    let failure = "";
    try {
      await build({
        configFile: false,
        envFile: false,
        root: directory,
        cacheDir: join(directory, ".cache"),
        customLogger: { info: () => undefined, warn: (message: string) => void logged.push(message), warnOnce: (message: string) => void logged.push(message), error: () => undefined, clearScreen: () => undefined, hasErrorLogged: () => false, hasWarned: false },
        plugins: guarded ? [uiNoBrowserExternalBuildPlugin() as unknown as PluginOption] : [],
        build: { write: false, minify: false, reportCompressedSize: false, modulePreload: false, rollupOptions: { input: join(directory, "entry.js") } },
      });
    } catch (error) {
      failure = (error as Error).message;
    }
    const text = guarded ? failure : logged.join("\n");
    const pairs = [...text.matchAll(guarded ? GUARD_FAILURE : VITE_WARNING)].map(([, module, importer]) => ({ module: module!, importer: relative(directory, importer!) })).sort((left, right) => left.module.localeCompare(right.module));
    return { failed: failure !== "", pairs };
  } finally {
    rmSync(directory, { recursive: true, force: true });
  }
}

const reached = 'import { createHash } from "node:crypto";\nimport { readFile } from "node:fs/promises";\nglobalThis.reached = [createHash, readFile];\n';
const clean = 'import { local } from "./local.js";\nglobalThis.local = local;\n';

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    reached: {
      subject: async () => {
        const { failed, pairs } = await bundled(reached, true);
        if (!failed) throw new Error("the guarded build did not fail");
        return { projection: { pairs } };
      },
      oracle: async () => ({ projection: { pairs: (await bundled(reached, false)).pairs } }),
    },
    clean: {
      subject: async () => {
        const { failed, pairs } = await bundled(clean, true);
        if (failed) throw new Error("the guarded build failed");
        return { projection: { pairs } };
      },
      oracle: async () => ({ projection: { pairs: (await bundled(clean, false)).pairs } }),
    },
  },
});
