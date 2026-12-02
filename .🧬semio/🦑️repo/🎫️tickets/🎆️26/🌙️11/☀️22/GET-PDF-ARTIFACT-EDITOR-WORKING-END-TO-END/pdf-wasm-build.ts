import { spawn } from "node:child_process";
import { once } from "node:events";
import { access, mkdir, rename, writeFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import { createInterface } from "node:readline";

const target = "wasm32-wasip2";

/** 🏗️ Runs the Hub Cargo command and captures the ingress gate's target directory. */
export async function runPdfCargo(command: string, args: readonly string[]) {
  const root = process.cwd();
  let child: ReturnType<typeof spawn> | undefined;
  let cancelled = false;
  const cancel = (name: NodeJS.Signals) => { cancelled = true; child?.kill(name); };
  process.on("SIGINT", cancel).on("SIGTERM", cancel);
  try {
    const cargo = ["cargo", "--store=shared", "--configuration=prototype", "--parallelism=1", "--lang=en", "--"];
    const running = spawn("repo", [...cargo, command, "--manifest-path", join("🌎️hub", "Cargo.toml"), ...args], { cwd: root, stdio: ["ignore", "pipe", "pipe"] });
    child = running;
    let targetDirectory: string | undefined;
    const read = async (input: NodeJS.ReadableStream, output: NodeJS.WritableStream) => {
      for await (const line of createInterface({ input, crlfDelay: Infinity })) {
        output.write(`${line}\n`);
        if (line.startsWith("CARGO_TARGET_DIR=")) targetDirectory = line.slice("CARGO_TARGET_DIR=".length);
      }
    };
    const [[status]] = await Promise.all([once(running, "close"), read(running.stdout, process.stdout), read(running.stderr, process.stderr)]);
    if (cancelled) throw new Error("PDF Cargo command cancelled");
    if (status !== 0) throw new Error(`repo cargo ${command} exited with ${status}`);
    return targetDirectory;
  } finally {
    process.off("SIGINT", cancel).off("SIGTERM", cancel);
  }
}

/** 🧩️ Builds a component set together and verifies the expected WASM files exist. */
export async function buildPrototypeWasm(packages: readonly string[]) {
  const directory = await runPdfCargo("build", [...packages.flatMap(name => ["-p", name]), "--lib", "--target", target, "--profile", "prototype"]);
  if (!directory) throw new Error("The Cargo ingress gate reported no CARGO_TARGET_DIR");
  const components = join(directory, target, "prototype");
  await Promise.all(packages.map(name => access(join(components, `${name.replaceAll("-", "_")}.wasm`))));
  return components;
}

/** 🧾️ Publishes a build directory for the staging command after its inputs are ready. */
export async function writeWasmDirectoryReceipt(receipt: string, directory: string) {
  await mkdir(dirname(receipt), { recursive: true });
  const pending = `${receipt}.${process.pid}.next`;
  await writeFile(pending, `${directory}\n`);
  await rename(pending, receipt);
}
