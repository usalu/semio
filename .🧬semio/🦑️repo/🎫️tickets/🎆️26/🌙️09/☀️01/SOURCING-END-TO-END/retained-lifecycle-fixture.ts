import { mkdirSync } from "node:fs";
import { join } from "node:path";
import { runLifecycle } from "./retained-lifecycle.ts";
const [scenario, out] = process.argv.slice(2);
const command = (script: string) => ({ command: "repo", args: ["tools", "exec", "--light", "python", "--", "-c", script] });
const sleep = "import time; time.sleep(20)";
const owner = command(scenario === "owner" ? "import time; time.sleep(.5)" : sleep);
const watcher = () => {
  if (scenario === "nested") {
    const inner = join(out!, "inner");
    mkdirSync(inner);
    return { command: "repo", args: ["tools", "exec", "--light", "bun", "--", import.meta.path, "fail", inner] };
  }
  return command(scenario === "owner" || scenario === "interrupt" ? sleep : `import time,sys; time.sleep(.5); sys.exit(${scenario === "fail" ? 7 : 0})`);
};
process.exit(await runLifecycle(owner, watcher, out!));
