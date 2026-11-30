import { join } from "node:path";

/** 🏗️ Builds the native descriptor and the PDF components through the repository Cargo ingress gate (`repo cargo`, one cargo at a time) with the gate's own prototype profile (the gate refuses `--config` overrides); the outputs are located by `locate-pdf-component-outputs.ts`.
 * Usage: `bun rebuild-pdf-wasm.ts [--components-only|--editor-only]` from the workspace root. */
const root = process.cwd(), ticket = import.meta.dir;
const workspace = join(root, "🌎️hub/Cargo.toml");
const target = "wasm32-wasip2";
const editorOnly = process.argv[2] === "--editor-only";
const componentsOnly = editorOnly || process.argv[2] === "--components-only";
if (process.argv.length > 3 || (process.argv[2] && !componentsOnly)) throw new Error("Expected --components-only, --editor-only or no arguments");
const components = (editorOnly ? ["1-7-editors"] : ["1-4", "1-7-editors", "1-7-viewers"]).flatMap(id => ["-p", `semio-hub-stdio-pdf-${id}-component`]);
const cargo = ["repo", "cargo", "--store=shared", "--configuration=prototype", "--parallelism=2", "--lang=en", "--"];
let child: ReturnType<typeof Bun.spawn> | undefined;
for (const signal of ["SIGINT", "SIGTERM"] as const) process.on(signal, () => child?.kill(signal));

async function quiet() {
  while (Bun.spawnSync(["pgrep", "-f", "bin/cargo|bin/rustc"]).exitCode === 0) await Bun.sleep(15000);
}

async function run(command: string[]) {
  await quiet();
  child = Bun.spawn(command, { cwd: root, stdin: "ignore", stdout: "inherit", stderr: "inherit" });
  const status = await child.exited;
  if (status !== 0) throw new Error(`${command.join(" ")} exited with ${status}`);
}

if (!componentsOnly) await run([...cargo, "test", "--manifest-path", workspace, "-p", "semio-hub-stdio-pdf", "--test", "committed_descriptor"]);
await run([...cargo, "build", "--manifest-path", workspace, ...components, "--lib", "--target", target, "--profile", "prototype"]);
