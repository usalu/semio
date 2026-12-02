import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { dirname, isAbsolute, join } from "node:path";

/** 🔑️ Provisions the two dev-collaboration humans (`credential set`, password on stdin) into the running dev hub's data root, read from the owner's log or `S_PRESENCE_HUB_DATA`.
 * Usage: `bun presence-live-users.ts <owner log>` from the workspace root; `S_OS_HUB_BIN` overrides the managed executable.
 * @see ./presence-live.sh */
const root = process.cwd();
const { COLLAB_E2E_USER1_EMAIL, COLLAB_E2E_USER1_PASSWORD, COLLAB_E2E_USER1_DISPLAY, COLLAB_E2E_USER2_EMAIL, COLLAB_E2E_USER2_PASSWORD, COLLAB_E2E_USER2_DISPLAY } = await import(join(root, "🌎️hub/🧪️tests/🤝️dev-collaboration/⚙️constants-relay-and-recorder/🟦️.ts"));
const line = process.env.S_PRESENCE_HUB_DATA ? null : /admin capability in (.+)$/mu.exec(readFileSync(process.argv[2]!, "utf8"));
const dataRoot = process.env.S_PRESENCE_HUB_DATA ?? (line && dirname(line[1]!.trim()));
if (!dataRoot || !isAbsolute(dataRoot)) throw new Error("an absolute hub data root is required");
const { publishedCargoArtifactDirectoryV1 } = await import(join(root, "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📤️published/🟦️.ts"));
const binary = process.env.S_OS_HUB_BIN ?? join(publishedCargoArtifactDirectoryV1(join(root, ".cache/b/r/m"), join(root, "🌎️hub/📦️packages/🦀️rust/Cargo.toml"), "release"), process.platform === "win32" ? "os-hub.exe" : "os-hub");
for (const [email, password, display] of [[COLLAB_E2E_USER1_EMAIL, COLLAB_E2E_USER1_PASSWORD, COLLAB_E2E_USER1_DISPLAY], [COLLAB_E2E_USER2_EMAIL, COLLAB_E2E_USER2_PASSWORD, COLLAB_E2E_USER2_DISPLAY]]) {
  const result = spawnSync(binary, ["credential", "set", "--email", email, "--display-name", display], { env: { ...process.env, OS_HUB_DATA: dataRoot }, input: password, encoding: "utf8" });
  if (result.status !== 0) throw new Error(`credential set ${email} failed: ${result.stderr}`);
  console.log(`provisioned ${email} -> ${result.stdout.trim().slice(0, 80)}`);
}
