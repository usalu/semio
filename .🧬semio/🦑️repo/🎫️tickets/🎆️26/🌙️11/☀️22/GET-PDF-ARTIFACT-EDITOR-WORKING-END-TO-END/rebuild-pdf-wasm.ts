import { join } from "node:path";
import { readFile } from "node:fs/promises";

/** 🏗️ Builds the native descriptor and all three PDF components using the pinned compiler, then verifies and stages their browser modules. */
const root = process.cwd(), ticket = import.meta.dir;
const generated = join(ticket, "🗑️generated");
const workspace = join(root, "🌎️hub/Cargo.toml");
const python = Bun.which("python3") ?? Bun.which("python") ?? "python";
const config = Bun.TOML.parse(await readFile(join(root, ".cargo/config.toml"), "utf8")) as { target: Record<string, { rustflags: string[] }> };
const target = "wasm32-wasip2";
const flags = config.target[target]!.rustflags.map(flag => flag === "threads=0" ? "threads=1" : flag);
const guestCache = process.env.PDF_WASM_CACHE ?? "lane-w";
if (guestCache !== "lane-w" && guestCache !== "editor-guest") throw new Error("Unknown PDF guest compilation cache");
const guestDirectory = guestCache === "editor-guest" ? join(generated, guestCache) : join(generated, "native-target", guestCache);
const editorOnly = process.argv[2] === "--editor-only";
const components = (editorOnly ? ["1-7-editors"] : ["1-4", "1-7-editors", "1-7-viewers"]).flatMap(id => ["-p", `semio-hub-stdio-pdf-${id}-component`]);
const profile = ["inherits=\"dev\"", "opt-level=\"z\"", "debug=0", "codegen-units=16", "incremental=false", "lto=\"off\"", "strip=\"none\""].flatMap(setting => ["--config", `profile.prototype.${setting}`]);
const cargo = [python, join(ticket, "check-current-build.py")];
let child: ReturnType<typeof Bun.spawn> | undefined;
for (const signal of ["SIGINT", "SIGTERM"] as const) process.on(signal, () => child?.kill(signal));

async function run(command: string[]) {
  child = Bun.spawn(command, { cwd: root, stdin: "ignore", stdout: "inherit", stderr: "inherit" });
  const status = await child.exited;
  if (status !== 0) throw new Error(`${command.join(" ")} exited with ${status}`);
}

const componentsOnly = editorOnly || process.argv[2] === "--components-only";
if (process.argv.length > 3 || (process.argv[2] && !componentsOnly)) throw new Error("Expected --components-only, --editor-only or no arguments");
if (!componentsOnly) await run([...cargo, "registration", "test", "--manifest-path", workspace, "-p", "semio-hub-stdio-pdf", "--test", "committed_descriptor"]);
await run([...cargo, guestCache, ...profile, "--config", `target.${target}.rustflags=${JSON.stringify(flags)}`, "build", "--manifest-path", workspace, ...components, "--lib", "--target", target, "--profile", "prototype"]);
if (!componentsOnly) await run([process.execPath, join(ticket, "stage-pdf-component.ts"), join(guestDirectory, "t", target, "prototype"), join(generated, "wasm-transpile"), join(generated, "native-target/registration/b/tmp/stdio-pdf-described")]);
