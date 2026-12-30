# Acceptance runner cancellation candidate, 01:11

Current SHA-256 `1bddef4090f4244ca3d7d781bdc600922d0a925cb8619d2d5b9f0ff078b8b931`; proposed SHA-256 `8b0db6532022130f19929ad93818c8b36e4e3437e3c2dd0c86b0f7de5734eefb`. Exact current-to-candidate patch follows; no runner edit applied. `runOwnedCommand` owns process-tree termination, forwards output, and waits for settlement. The synchronous output consumer writes each admitted chunk to the exclusive log; the finite values are per-chunk in stream mode, not a total log cap. The same signal reaches publication checks and all eight smoke/oracle launches; a pre-aborted signal refuses before log or child creation. Main retains sole SIGINT/SIGTERM controller. Verify managed cleanup and error handling on all target platforms; this proposal has not been run or compiled.

Existing tests: `bim-acceptance-runner.test.mjs` has successful managed child evidence and scenario cancellation, while `browser-acceptance-cancellation-0037.md` records earlier no-child/no-log test that is now missing. Add neutral vectors and managed tests for pre-abort, abort during a child with descendant, between smoke and oracle, failure/stream closure, and listener cleanup; use owned-execution cancellation tests as cross-platform authority. Do not equate root exit to descendant settlement without the owned helper contract.

```diff
--- current/bim-acceptance-runner.mjs
+++ candidate/bim-acceptance-runner.mjs
@@ -1,7 +1,7 @@
 import assert from "node:assert/strict";
-import { spawn } from "node:child_process";
 import { createHash } from "node:crypto";
-import { createWriteStream, existsSync, readdirSync } from "node:fs";
+import { closeSync, existsSync, openSync, readdirSync, writeSync } from "node:fs";
+import { runOwnedCommand } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🎛️owned-execution/🟦️.ts";
 import { mkdir, readFile, rename, stat, writeFile } from "node:fs/promises";
 import { isAbsolute, join, resolve, win32 } from "node:path";
 import { fileURLToPath, pathToFileURL } from "node:url";
@@ -234,25 +234,21 @@
   return { args: [...grant, "--", runtime, ...payload], env: hostEnv };
 }
 
-export async function run(command, args, env, log) {
+export async function run(command, args, env, log, signal) {
+  signal?.throwIfAborted();
   if (command === "repo") ({ args, env } = acceptanceRuntimeV1(args, { ...env, SEMIO_TOOL_PYTHON: managedPythonV1() ?? env.SEMIO_TOOL_PYTHON }));
+  signal?.throwIfAborted();
   console.log(`Starting ${log}`);
-  const stream = createWriteStream(log, { flags: "wx" });
-  const child = spawn(command, args, { cwd: process.cwd(), env, stdio: ["ignore", "pipe", "pipe"] });
-  const interrupt = () => child.kill("SIGINT");
-  process.once("SIGINT", interrupt);
-  process.once("SIGTERM", interrupt);
-  for (const [source, target] of [[child.stdout, process.stdout], [child.stderr, process.stderr]]) {
-    source.on("data", chunk => { target.write(chunk); stream.write(chunk); });
-  }
+  const fd = openSync(log, "wx");
   try {
-    const status = await new Promise((resolve, reject) => { child.once("error", reject); child.once("close", (code, signal) => resolve({ code, signal })); });
-    await new Promise((resolve, reject) => stream.end(error => error ? reject(error) : resolve()));
-    assert.equal(status.code, 0, `${command} failed: ${JSON.stringify(status)}`);
+    await runOwnedCommand(command, args, process.cwd(), log, 0, {
+      env, signal, outputStyle: "stream-without-prefixes",
+      output: { maximumBytes: 65536, maximumLines: 65536, stream: true },
+      outputConsumer: bytes => { let offset = 0; while (offset < bytes.length) offset += writeSync(fd, bytes, offset, bytes.length - offset); },
+    });
+    signal?.throwIfAborted();
   } finally {
-    process.removeListener("SIGINT", interrupt);
-    process.removeListener("SIGTERM", interrupt);
-    stream.destroy();
+    closeSync(fd);
   }
 }
 
@@ -316,7 +312,7 @@
   await mkdir(folder, { recursive: false });
   const cleanEnv = Object.fromEntries(Object.entries(process.env).filter(([key]) => !key.startsWith("BIM_")));
   const env = { ...cleanEnv, BIM_SMOKE_URL: home, BIM_SOURCE_ROOT: sourceRoot, BIM_NATIVE_PROVENANCE: provenance, BIM_PUBLICATION_MODULE: publicationModule, BIM_VERIFY_CORES: "1", BIM_STATIC_CORES: options["--publication"] === "release" ? "1" : "0", BIM_REQUIRE_CURRENT: "1", PYTHONDONTWRITEBYTECODE: "1" };
-  const verify = name => run("repo", ["tools", "exec", "--light", "bun", "--", join(ticket, "verify-bim-publication.ts"), ...options.sources], env, join(folder, name + ".log"));
+  const verify = name => run("repo", ["tools", "exec", "--light", "bun", "--", join(ticket, "verify-bim-publication.ts"), ...options.sources], env, join(folder, name + ".log"), signal);
   signal.throwIfAborted();
   await verify("publication-before");
   signal.throwIfAborted();
@@ -338,14 +334,14 @@
     const original = scenario.file && join(output, scenario.file);
     const smokeEnv = scenarioEnvironmentV1({ ...env, BIM_SMOKE_OUTPUT_DIR: output }, sha, scenario, options.worldFormats, options.houseSheetsBcf, options["--gbxml-diagnostics"]);
     if (options["--surface-probe"] === "on") smokeEnv.BIM_SMOKE_SURFACE_PROBE = "1";
-    await run("repo", ["capacity", "run", `--memory=${scenario.memory ?? 3072}`, "--cpu=1", "--", "repo", "tools", "exec", "--light", "bun", "--", join(ticket, scenario.script ?? "bim-browser-smoke.ts")], smokeEnv, join(folder, scenario.name + ".log"));
+    await run("repo", ["capacity", "run", `--memory=${scenario.memory ?? 3072}`, "--cpu=1", "--", "repo", "tools", "exec", "--light", "bun", "--", join(ticket, scenario.script ?? "bim-browser-smoke.ts")], smokeEnv, join(folder, scenario.name + ".log"), signal);
     if (original) {
       assert.ok((await stat(original)).isFile(), `Fresh download missing: ${original}`);
       const download = join(folder, scenario.file);
       await rename(original, download);
-      if (!scenario.format || scenario.format === "ifc") await run("repo", ifcOracleArgsV1(options["--ifc-reader"], join(ticket, scenario.ifcOracle ?? "bim-ifc-oracle.py"), download, ...(scenario.oracle ? [scenario.oracle] : [])), env, join(folder, scenario.name + "-ifc.log"));
-      else if (scenario.format === "glb") await run("repo", ["tools", "exec", "--light", "bun", "--", join(ticket, "bim-world-format-oracle.ts"), download], env, join(folder, scenario.name + "-oracle.log"));
-      else await run("repo", ["tools", "exec", "--light", "python", "--", join(ticket, "bim-house-single-format-oracle.py"), scenario.format, download], env, join(folder, scenario.name + "-oracle.log"));
+      if (!scenario.format || scenario.format === "ifc") await run("repo", ifcOracleArgsV1(options["--ifc-reader"], join(ticket, scenario.ifcOracle ?? "bim-ifc-oracle.py"), download, ...(scenario.oracle ? [scenario.oracle] : [])), env, join(folder, scenario.name + "-ifc.log"), signal);
+      else if (scenario.format === "glb") await run("repo", ["tools", "exec", "--light", "bun", "--", join(ticket, "bim-world-format-oracle.ts"), download], env, join(folder, scenario.name + "-oracle.log"), signal);
+      else await run("repo", ["tools", "exec", "--light", "python", "--", join(ticket, "bim-house-single-format-oracle.py"), scenario.format, download], env, join(folder, scenario.name + "-oracle.log"), signal);
     }
     for (const file of [...extra, ...sheetsBcf]) {
       const original = join(output, file), download = join(folder, file);
@@ -353,15 +349,15 @@
       await rename(original, download);
     }
     if (extra.length) {
-      await run("repo", ["tools", "exec", "--light", "bun", "--", join(ticket, "bim-world-format-oracle.ts"), join(folder, extra[0])], env, join(folder, "house-glb.log"));
-      await run("repo", ["tools", "exec", "--light", "python", "--", join(ticket, "bim-world-format-oracle.py"), join(folder, extra[1]), join(folder, extra[2])], env, join(folder, "house-xml.log"));
-    }
-    if (sheetsBcf.length) await run("repo", ["tools", "exec", "--light", "python", "--", join(ticket, "bim-house-exports-oracle.py"), ...sheetsBcf.map(file => join(folder, file))], env, join(folder, "house-sheets-bcf.log"));
+      await run("repo", ["tools", "exec", "--light", "bun", "--", join(ticket, "bim-world-format-oracle.ts"), join(folder, extra[0])], env, join(folder, "house-glb.log"), signal);
+      await run("repo", ["tools", "exec", "--light", "python", "--", join(ticket, "bim-world-format-oracle.py"), join(folder, extra[1]), join(folder, extra[2])], env, join(folder, "house-xml.log"), signal);
+    }
+    if (sheetsBcf.length) await run("repo", ["tools", "exec", "--light", "python", "--", join(ticket, "bim-house-exports-oracle.py"), ...sheetsBcf.map(file => join(folder, file))], env, join(folder, "house-sheets-bcf.log"), signal);
     if (scenario.file === houseIfc) pairedExports.add(houseIfc);
     if (scenario.file === houseBcf || sheetsBcf.includes(houseBcf)) pairedExports.add(houseBcf);
     if (pairedExports.size === 2) {
       pairedExports.clear();
-      await run("repo", ifcOracleArgsV1(options["--ifc-reader"], join(ticket, "bcf-ifc-membership-oracle.py"), join(folder, houseIfc), join(folder, houseBcf)), env, join(folder, "house-bcf-ifc.log"));
+      await run("repo", ifcOracleArgsV1(options["--ifc-reader"], join(ticket, "bcf-ifc-membership-oracle.py"), join(folder, houseIfc), join(folder, houseBcf)), env, join(folder, "house-bcf-ifc.log"), signal);
     }
   }, options.scenarios, {
     keepGoing: options.keepGoing,
```
