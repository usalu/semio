import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";

/** 🔑️ Provisions the two dev-collaboration humans (`credential set`, password on stdin) into the running dev hub's data root, read from the owner's `[dev-local-hub] ready ... admin capability in <root>/<file>` line; the hub binary is `S_OS_HUB_BIN`.
 * Usage: `S_OS_HUB_BIN=<os-hub> bun presence-live-users.ts <owner log>` from the workspace root.
 * @see ./presence-live.sh */
const root = process.cwd();
const { COLLAB_E2E_USER1_EMAIL, COLLAB_E2E_USER1_PASSWORD, COLLAB_E2E_USER1_DISPLAY, COLLAB_E2E_USER2_EMAIL, COLLAB_E2E_USER2_PASSWORD, COLLAB_E2E_USER2_DISPLAY } = await import(join(root, "🌎️hub/🧪️tests/🤝️dev-collaboration/⚙️constants-relay-and-recorder/🟦️.ts"));
const line = /admin capability in (.+)$/mu.exec(readFileSync(process.argv[2]!, "utf8"));
if (line === null) throw new Error("the owner log names no data root");
const dataRoot = dirname(line[1]!.trim());
const binary = process.env.S_OS_HUB_BIN;
if (!binary) throw new Error("S_OS_HUB_BIN names no hub binary");
for (const [email, password, display] of [[COLLAB_E2E_USER1_EMAIL, COLLAB_E2E_USER1_PASSWORD, COLLAB_E2E_USER1_DISPLAY], [COLLAB_E2E_USER2_EMAIL, COLLAB_E2E_USER2_PASSWORD, COLLAB_E2E_USER2_DISPLAY]]) {
  const result = spawnSync(binary, ["credential", "set", "--email", email, "--display-name", display], { env: { ...process.env, OS_HUB_DATA: dataRoot }, input: password, encoding: "utf8" });
  if (result.status !== 0) throw new Error(`credential set ${email} failed: ${result.stderr}`);
  console.log(`provisioned ${email} -> ${result.stdout.trim().slice(0, 80)}`);
}
