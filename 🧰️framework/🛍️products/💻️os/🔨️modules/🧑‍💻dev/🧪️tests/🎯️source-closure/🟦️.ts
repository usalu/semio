/** 🎯️ The source closure keeps unrelated tsconfig edits away from the dev host: unit law of the predicate plus a real Vite server. */
import { mkdirSync, mkdtempSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import ts from "typescript";
import { createServer } from "vite";
import { describe, expect, it } from "vitest";
import { createSourceClosureV1, isProjectConfigurationFileV1, parseProjectConfigurationV1 } from "../../🔌️vite-plugins/🔖️source-freshness/🎯️closure/🟦️.ts";
import { createSourceFreshnessRegistry, semioSourceFreshnessVitePlugins } from "../../🔌️vite-plugins/🔖️source-freshness/🟦️.ts";

const sandbox = (): string => realpathSync(mkdtempSync(join(tmpdir(), "semio-closure-")));
const write = (file: string, text: string): string => (mkdirSync(join(file, ".."), { recursive: true }), writeFileSync(file, text), file);

describe("source closure predicate", () => {
  const layout = (root: string) => {
    write(join(root, "base/tsconfig.base.json"), `{ // shared\n "compilerOptions": { "strict": true, },\n}`);
    write(join(root, "app/tsconfig.json"), `{ "extends": "../base/tsconfig.base", /* c */ "references": [{ "path": "../lib" }] }`);
    write(join(root, "lib/tsconfig.json"), `{}`);
    write(join(root, "app/src/main.ts"), "export {};");
    write(join(root, "cad/tsconfig.json"), `{}`);
    write(join(root, "cad/other.ts"), "export {};");
    write(join(root, "app/vendor/nested/tsconfig.json"), `{}`);
    const registry = createSourceFreshnessRegistry();
    registry.record(join(root, "app/src/main.ts"));
    return createSourceClosureV1({ root: join(root, "app"), view: registry, configurationDependencies: () => [join(root, "app/config.ts")] });
  };

  it("admits the governing tsconfig with its extends and references and rejects every unrelated one", () => {
    const root = sandbox();
    try {
      const closure = layout(root);
      for (const file of ["app/tsconfig.json", "base/tsconfig.base.json", "lib/tsconfig.json"]) expect(closure.admits(join(root, file), true), file).toBe(true);
      for (const file of ["cad/tsconfig.json", "app/vendor/nested/tsconfig.json", "tickets/x/tsconfig.json"]) expect(closure.admits(join(root, file), true), file).toBe(false);
    } finally { rmSync(root, { recursive: true, force: true }); }
  });

  it("admits modules, their directory siblings, the root's files and config dependencies only", () => {
    const root = sandbox();
    try {
      const closure = layout(root);
      for (const file of ["app/src/main.ts", "app/src/new.ts", "app/index.html", "app/config.ts"]) expect(closure.admits(join(root, file)), file).toBe(true);
      for (const file of ["cad/other.ts", "tickets/x/log.json", "app/vendor/y.ts"]) expect(closure.admits(join(root, file)), file).toBe(false);
    } finally { rmSync(root, { recursive: true, force: true }); }
  });

  it("follows a tsconfig that appears nearer to a module once the governing set is recomputed", () => {
    const root = sandbox();
    try {
      const closure = layout(root);
      const nearer = write(join(root, "app/src/tsconfig.json"), "{}");
      expect(closure.admits(nearer, true)).toBe(true);
      expect(closure.admits(join(root, "app/tsconfig.json"), true)).toBe(false);
    } finally { rmSync(root, { recursive: true, force: true }); }
  });

  it("follows a package-name extends through node_modules like TypeScript, from the nearest ancestor that holds the package", () => {
    const root = sandbox();
    try {
      write(join(root, "node_modules/@scope/base/tsconfig.json"), `{ "extends": "./inner.json" }`);
      write(join(root, "node_modules/@scope/base/inner.json"), "{}");
      write(join(root, "node_modules/plain-config/tsconfig.json"), "{}");
      write(join(root, "app/tsconfig.json"), `{ "extends": ["@scope/base", "plain-config/tsconfig.json"] }`);
      write(join(root, "app/src/main.ts"), "export {};");
      const registry = createSourceFreshnessRegistry();
      registry.record(join(root, "app/src/main.ts"));
      const closure = createSourceClosureV1({ root: join(root, "app"), view: registry });
      for (const file of ["node_modules/@scope/base/tsconfig.json", "node_modules/@scope/base/inner.json", "node_modules/plain-config/tsconfig.json"]) expect(closure.admits(join(root, file), true), file).toBe(true);
      write(join(root, "node_modules/other/tsconfig.json"), "{}");
      expect(closure.admits(join(root, "node_modules/other/tsconfig.json"), true)).toBe(false);
      const parsed = ts.getParsedCommandLineOfConfigFile(join(root, "app/tsconfig.json"), undefined, { ...ts.sys, onUnRecoverableConfigFileDiagnostic: () => undefined });
      const extended = (parsed?.options.configFile?.extendedSourceFiles ?? []).map((file) => realpathSync(file)).sort();
      expect(extended, "TypeScript's own extends resolution names exactly the files the closure admits").toEqual(["node_modules/@scope/base/inner.json", "node_modules/@scope/base/tsconfig.json", "node_modules/plain-config/tsconfig.json"].map((file) => join(root, file)).sort());
    } finally { rmSync(root, { recursive: true, force: true }); }
  });

  it("recognises exactly the project configuration file names", () => {
    for (const name of ["tsconfig.json", "jsconfig.json", "tsconfig.app.json", "tsconfig.base.json"]) expect(isProjectConfigurationFileV1(`/x/${name}`), name).toBe(true);
    for (const name of ["package.json", "tsconfig.ts", "mytsconfig.json", "tsconfigs.json"]) expect(isProjectConfigurationFileV1(`/x/${name}`), name).toBe(false);
  });

  it.each([`{ "a": 1, // c\n "b": [1, 2,], /* x */ "c": "// not a comment" }`, `{"extends":"./a","compilerOptions":{"paths":{"@/*":["./*"]}}}`])("parses like TypeScript's own tsconfig reader: %s", (text) => {
    expect(parseProjectConfigurationV1(text)).toEqual(ts.parseConfigFileTextToJson("tsconfig.json", text).config);
  });
});

describe("dev server tsconfig reload", () => {
  it("reloads for the served app's own tsconfig and ignores every unrelated one", async () => {
    const root = sandbox(), info: string[] = [];
    try {
      const app = join(root, "app");
      write(join(app, "tsconfig.json"), "{}");
      write(join(app, "index.html"), `<script type="module" src="/main.ts"></script>`);
      write(join(app, "main.ts"), "export const value: number = 1;");
      const unrelated = write(join(root, "cad/tsconfig.json"), "{}");
      const logger = { hasWarned: false, info: (message: string) => { info.push(message); }, warn() {}, warnOnce() {}, error() {}, clearScreen() {}, hasErrorLogged: () => false };
      const server = await createServer({ root: app, configFile: false, logLevel: "silent", customLogger: logger, cacheDir: join(root, ".vite"), optimizeDeps: { noDiscovery: true, include: [] }, server: { port: 0, host: "127.0.0.1", watch: null, hmr: false, middlewareMode: true }, plugins: [...semioSourceFreshnessVitePlugins({ repoRoot: root })] });
      try {
        await server.transformRequest("/main.ts");
        const own = join(app, "tsconfig.json");
        const reloads = () => info.filter((line) => line.includes("changed tsconfig file detected"));
        const pause = (milliseconds: number) => new Promise((resolve) => setTimeout(resolve, milliseconds));
        for (const deadline = Date.now() + 20_000; reloads().length === 0 && Date.now() < deadline; await pause(100)) writeFileSync(own, `{ "n": ${Date.now()} }`);
        expect(reloads().length, "the app's own tsconfig must reload (this also proves the watcher is armed)").toBeGreaterThan(0);
        expect(reloads()[0]!.replaceAll("\\", "/")).toContain(own.replaceAll("\\", "/"));
        const before = reloads().length;
        for (let index = 0; index < 5; index++) { writeFileSync(unrelated, `{ "n": ${index} }`); await pause(150); }
        await pause(1_500);
        expect(reloads().length, "an unrelated tsconfig must not clear the cache or reload pages").toBe(before);
      } finally { await server.close(); }
    } finally { rmSync(root, { recursive: true, force: true }); }
  }, 60_000);
});
