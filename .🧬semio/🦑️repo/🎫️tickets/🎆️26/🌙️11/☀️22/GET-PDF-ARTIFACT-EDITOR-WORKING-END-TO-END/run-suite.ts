import { mkdir, readFile, rm } from "node:fs/promises";
import { basename, join, resolve, sep } from "node:path";

/** 🎯️ Runs ONE e2e suite script against the already staged PDF product without the full acceptance.
 * Usage (workspace root): `repo tools exec --light bun -- <ticket>/run-suite.ts <suite.ts> [steps...]`, e.g. `bun … run-suite.ts pdf-pane-journey.ts en`.
 * Reuses a host given in `PDF_PANE_URL`, else starts `serve-pdf-native.ts`; fixtures are generated once into `🗑️generated/run-suite-fixtures`; the suite runs under `repo capacity run` (the host warden kills a grantless headless browser); reports land in `🗑️generated/run-suite/<suite>`.
 * @see ./e2e-harness-lifecycle.md */

const [source, ...steps] = process.argv.slice(2);
if (!source) throw new Error("Usage: run-suite.ts <suite.ts> [steps...]");
const here = import.meta.dir;
const root = process.cwd();
const generated = join(here, "🗑️generated");
const fixtures = join(generated, "run-suite-fixtures");
const id = basename(source, ".ts");
const output = process.env.PDF_JOURNEY_OUT ?? join("run-suite", id);
const outputDirectory = resolve(generated, output);
if (!outputDirectory.startsWith(generated + sep)) throw new Error("Suite output must stay inside the ticket's generated directory");
await mkdir(outputDirectory, { recursive: true });
const state = join(root, ".cache/b/p/m", `pdf-run-suite-${process.pid}`);
await mkdir(fixtures, { recursive: true });
if (!await Bun.file(join(fixtures, "doc.pdf")).exists()) {
  for (const fixture of ["document", "content", "annotations", "resources", "png"]) {
    const { python } = await import("./command-python.ts");
    const made = Bun.spawnSync([...python, join(here, `${fixture}-fixture.py`), fixtures], { cwd: root });
    if (made.exitCode !== 0) throw new Error(`fixture ${fixture} failed: ${made.stderr}`);
  }
}
let server: ReturnType<typeof Bun.spawn> | undefined;
let child: ReturnType<typeof Bun.spawn> | undefined;
const ready = join(generated, `run-suite-ready-${process.pid}`);
const cancellation = new AbortController();
const cancel = (signal: "SIGINT" | "SIGTERM") => {
  cancellation.abort(new Error(`PDF suite cancelled by ${signal}`));
  child?.kill(signal);
};
process.on("SIGINT", cancel);
process.on("SIGTERM", cancel);
try {
  let address = process.env.PDF_PANE_URL;
  if (!address) {
    server = Bun.spawn([process.execPath, join(here, "serve-pdf-native.ts")], {
      cwd: root, env: { ...process.env, S_OS_PORT: "0", S_DATA_DIR: join(state, "data"), SEMIO_VITE_CACHE_DIRECTORY: join(state, "vite"), PDF_HOST_READY: ready },
      stdout: Bun.file(join(outputDirectory, "host.log")), stderr: Bun.file(join(outputDirectory, "host.log.err")),
    });
    for (const deadline = Date.now() + 300_000; !address && Date.now() < deadline; await Bun.sleep(500)) {
      cancellation.signal.throwIfAborted();
      if (server.exitCode !== null) throw new Error(`PDF host exited with ${server.exitCode}`);
      const candidate = await readFile(ready, "utf8").catch(() => "");
      if (/^http:\/\/127\.0\.0\.1:\d+\/$/u.test(candidate) && await fetch(candidate, { signal: AbortSignal.any([cancellation.signal, AbortSignal.timeout(5000)]) }).then(response => response.ok, () => false)) address = candidate;
    }
    if (!address) throw new Error("The PDF editor host did not answer within 300 s");
  }
  cancellation.signal.throwIfAborted();
  console.log(`host ${address}`);
  child = Bun.spawn(["repo", "capacity", "run", "--memory=2048", "--", process.execPath, join(here, source), ...steps], {
    cwd: root, stdout: "inherit", stderr: "inherit",
    env: { ...process.env, SEMIO_LANGUAGE: "en", PDF_PANE_URL: address, PDF_JOURNEY_OUT: output, PDF_JOURNEY_FIXTURES: fixtures, REBUILT: "1" },
  });
  process.exitCode = await child.exited;
  console.log(`report ${join(outputDirectory, "journey.json")}`);
} finally {
  if (server) {
    server.kill();
    await server.exited;
    await Promise.all([rm(ready, { force: true }), rm(state, { recursive: true, force: true })]);
  }
  process.off("SIGINT", cancel);
  process.off("SIGTERM", cancel);
}
