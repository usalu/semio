import { resolve } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { cargoProfileSelectorsV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🎟️admission/🟦️.ts";

const log = process.argv[2];
if (!log || log !== "--now" && !/^\.cache\/f\/runs\/[\w-]+\/output\.log$/u.test(log)) throw Error("The browser run log is required");
const cancellation = new AbortController();
let child: ReturnType<typeof Bun.spawn> | undefined;
for (const signal of ["SIGINT", "SIGTERM"] as const) {
  process.once(signal, () => {
    cancellation.abort(Error(signal));
    child?.kill(signal);
  });
}
if (log !== "--now") {
  console.log("Full native verification will start after this browser acceptance passes.");
  for (;;) {
    const file = Bun.file(log);
    const recent = await file.slice(Math.max(0, file.size - 131072)).text();
    const verdict = /^CAD browser acceptance exited (\d+)/mu.exec(recent);
    if (verdict) {
      if (verdict[1] !== "0") throw Error("Browser acceptance did not pass. Native verification remains pending.");
      break;
    }
    await delay(2000, undefined, { signal: cancellation.signal });
  }
}

const workspace = process.cwd();
const manifest = "✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/Cargo.toml";
const mode = "prototype";
const selectors = cargoProfileSelectorsV1(workspace, resolve(workspace, manifest), mode, "test")
  .filter(selector => !selector.startsWith("profile.prototype.inherits="))
  .map(selector => selector.replace(/^profile\.prototype\./u, "profile.test."));
const cargo = async (args: string[]) => {
  cancellation.signal.throwIfAborted();
  const serial = process.argv[3] === "--serial";
  const launch = serial ? ["--store=isolated", `--configuration=${mode}`, "--", args[0], "-j", "1", ...args.slice(1)] : ["--store=isolated", `--configuration=${mode}`, "--parallelism=1", "--", ...args];
  child = Bun.spawn(["repo", "cargo", ...launch, "--manifest-path", manifest], {
    stdin: "inherit", stdout: "inherit", stderr: "inherit",
  });
  return await child.exited;
};

process.exitCode = await cargo(["test", "--workspace", "--locked", "--no-fail-fast", ...selectors.flatMap(selector => ["--config", selector])]);
