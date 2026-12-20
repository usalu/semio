/** 🧪️ Vitest config for `@semio-tech/framework-os-dev`. Every suite is an ordinary `include` entry that imports the
 * module it tests (the task-router entry `📜️script.ts` has no separate library entry point); the WIT mapping
 * suites of `🔌️plugin` join from the `long` level. */
import { existsSync, readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { defineConfig } from "vitest/config";
import { stripExecutableShebang } from "../../🧹️executable-source/🟦️.ts";

const testRoot = resolve(dirname(fileURLToPath(import.meta.url)), "../../📦️packages/🟦️typescript");

/** 🎚️`resolveTestLevel` (`🦑️repo/📚️library/📦️packages/🟦️typescript/🟦️.ts`) exports `testLevelAtLeast` and
 * publishes the active level in `SEMIO_TEST_LEVEL` before spawning Vitest. This config reads the env
 * variable rather than importing that module: Vite esbuild-bundles and executes the config's whole import
 * graph on every run, and pulling the repo tooling library in for one predicate cost more startup than the
 * `quick` level's entire wall-clock budget allows. */
const testLevelAtLeast = (level: "long" | "exhaustive"): boolean => (level === "long" ? ["long", "exhaustive"] : ["exhaustive"]).includes(process.env.SEMIO_TEST_LEVEL ?? "");

const root = resolve(dirname(fileURLToPath(import.meta.url)), "../../📦️packages/🟦️typescript");

/** 📚️ The generated playground catalog the suites read: the launcher's `SEMIO_PLUGIN_CATALOG`, else the output root the catalog owner's publication manifest declares (absent until the catalog is generated). */
const repoRoot = resolve(dirname(fileURLToPath(import.meta.url)), "../../../../../../..");
const catalogPublication = resolve(repoRoot, "✏️s/🧑‍💻dev/🧩️catalog/📣️publication/🔣️.json");
const catalogRoot = process.env.SEMIO_PLUGIN_CATALOG ?? (existsSync(catalogPublication) ? resolve(repoRoot, (JSON.parse(readFileSync(catalogPublication, "utf8")) as { outputRoot: string }).outputRoot) : undefined);

/** 🎚️WIT mapping suites whose every case spawns a full strict-TypeScript program check (~60 s each,
 * measured 2026-09-05) — far past the `quick` wall-clock budget, so they join the run from `long` upwards.
 * Their owning modules live under `🔌️plugin/`, not in this bundle, so the gate belongs here rather than in
 * a per-case `atTestLevel` inside runtime source. */
const WIT_MAPPING_MODULES = ["../../../🔌️plugin/📤️return/🟦️.ts", "../../../🔌️plugin/📥️poll/🏘️composition/🟦️.ts"];
const WIT_MAPPING_SUITES = ["../../../🔌️plugin/📤️return/🧪️tests/🧪️pluginreturnwit-maps-every-canonical-drive-to-the-exact-wit-nesting-and/🟦️.ts", "../../../🔌️plugin/📥️poll/🏘️composition/🧪️tests/🧪️pluginpollcompositionwit-preserves-the-canonical-six-scalars-and-exact-n/🟦️.ts"];
const witMappingSuites = testLevelAtLeast("long") ? WIT_MAPPING_SUITES : [];

export default defineConfig({
  root: testRoot,
  plugins: [
    {
      name: "semio-strip-executable-shebang",
      enforce: "pre",
      transform(source, id) {
        if (!/(?:^|[\\/])📜️script\.ts(?:[?#].*)?$/u.test(id) || !source.startsWith("#!")) return null;
        return { code: stripExecutableShebang(source), map: null };
      },
    },
  ],
  test: {
    root: testRoot,
    name: "@semio-tech/framework-os-dev",
    /** 🎚️Every suite this project collects is Node-side build tooling: the staging, staging-root and
     * config files reach `node:sqlite` / `bun:sqlite` lease stores, Bun's transpiler (`registryStaticImports`),
     * `node:vm` bridge harnesses and `fileURLToPath`, and NONE of them touches a DOM. The Canvas PNG pixel
     * parity module (`⚖️parity/🖼️pixels/🟦️.ts`) that once justified jsdom at `long` declares no
     * `describe`/`it` at all — it runs inside a real browser page — and is in neither `include` nor
     * `includeSource`, so the level-gated jsdom only ever told Vite to resolve this graph as a CLIENT one,
     * where a runtime builtin is refused outright ("Cannot bundle built-in module") and the runner's own
     * `Bun`/`URL` globals are replaced. That refusal failed the whole 88-law staging FILE and six of its laws. */
    environment: "node",
    ...(catalogRoot !== undefined && existsSync(catalogRoot) ? { env: { SEMIO_PLUGIN_CATALOG: catalogRoot } } : {}),
    // 🩹️ Never list one file in both `include` and `includeSource`: Vitest would collect it twice.
    include: ["../../🧪️tests/👥️two-human/🧩️opened/🧪️tests/🟦️.ts", "../../🧪️tests/🧪️time-travel/🚀️boot/🧪️tests/🟦️.ts", "../../🧪️tests/🧪️time-travel/✅️outcome/🧪️tests/🟦️.ts", "../../🧪️tests/🧪️time-travel/🪞️inventory/🧪️tests/🟦️.ts", "../../🧪️tests/⚖️scale-registry/🟦️.ts", "../../🧪️tests/💼️inference-service-law/🟦️.ts", "../../🧪️tests/🧩️contribution/🟦️.ts", "../../🧪️tests/✅️parity-verdict/🟦️.ts", "../../🧪️tests/🔖️channel-version/🟦️.ts", "../../🧪️tests/🧹️config/🟦️.ts", "../../🧪️tests/🎯️source-closure/🟦️.ts", "../../🧪️tests/🔌️staging-root/🟦️.ts", "../../🧪️tests/🧪️ticket-owned-browser-host-staging/🟦️.ts", "../../🧪️tests/🚀️local-hub/🟦️.ts", "../../🧪️tests/💤️idle-budget/🧮️reducers/🟦️.ts", "../../🧪️tests/🥾️boot-budget/🧮️reducers/🟦️.ts", "../../🧪️tests/🧮️program-matrix/🧮️reducers/🟦️.ts", "../../🧪️tests/⏱️interaction-latency/🧮️reducers/🟦️.ts", "../../🧪️tests/♨️hot-update/🟦️.ts", "../../🧪️tests/🚶️shell-interaction/🟦️.ts", ...witMappingSuites],
    coverage: { include: ["../../**/🟦️.ts", ...WIT_MAPPING_MODULES] },
  },
});
