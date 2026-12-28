/** 🧪️ Runs the complete Forms workspace native gate under a recorded repository tool invocation. */
import { spawn } from "node:child_process";
import { resolve } from "node:path";

const manifest = "✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms/📦️packages/🦀️rust/Cargo.toml";

/** 📋️ Keeps the structured workspace capture and both explicit Forms integration targets in one gate. */
export function formsNativeCommands(capture: string): string[][] {
  const capacity = ["--store=shared", "--configuration=prototype", "--parallelism=1"];
  const test = ["--", "test", "--locked", "--manifest-path", manifest];
  return [
    [...capacity, `--capture=${capture}`, ...test, "--workspace", "--lib"],
    [...capacity, ...test, "-p", "semio-s-artifact-forms-forms", "--test", "retirement_law"],
    [...capacity, ...test, "-p", "semio-s-artifact-forms-forms-forms", "--test", "editor-laws"],
  ];
}

if (import.meta.main) {
  const root = resolve(import.meta.dir, "../../../../../../..");
  if (resolve(process.cwd()) !== root || process.argv.length !== 2) throw Error("Forms native gate requires the repository root and no arguments");
  const capture = resolve(import.meta.dir, "🗑️generated/forms-native-capture.json");
  const control = new AbortController();
  const cancel = () => control.abort();
  process.once("SIGINT", cancel);
  process.once("SIGTERM", cancel);
  try {
    for (const args of formsNativeCommands(capture)) {
      if (control.signal.aborted) {
        process.exitCode = 130;
        break;
      }
      const code = await new Promise<number>((complete, fail) => {
        const child = spawn("repo", ["cargo", ...args], {
          cwd: root, stdio: "inherit", signal: control.signal,
          env: { ...process.env, SEMIO_LANGUAGE: "en", SEMIO_BUILD_MODE: "prototype" },
        });
        child.once("error", error => control.signal.aborted ? complete(130) : fail(error));
        child.once("close", (status, signal) => complete(status ?? (signal === "SIGINT" ? 130 : 1)));
      });
      if (code !== 0) {
        process.exitCode = code;
        break;
      }
    }
  } finally {
    process.removeListener("SIGINT", cancel);
    process.removeListener("SIGTERM", cancel);
  }
}
