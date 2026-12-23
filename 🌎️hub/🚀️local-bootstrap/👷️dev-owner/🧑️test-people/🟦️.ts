import { spawnSync } from "node:child_process";
import catalog from "./🔣️.json" with { type: "json" };

export type DevHubTestPersonV1 = Readonly<{ label: string; email: string; displayName: string; password: string }>;

/** 🧑️ The two public development accounts a local test Hub offers when `--test-people` is requested. */
export const DEV_HUB_TEST_PEOPLE_V1 = catalog.people as unknown as readonly [DevHubTestPersonV1, DevHubTestPersonV1];

/** 🌱️ Creates or resets the test accounts in a stopped loopback Hub's data root through its operator command; passwords travel on standard input only.
 * @see ../../../🔐️auth/📤️command/🦀️.rs */
export function seedDevHubTestPeopleV1(
  hub: Readonly<{ origin: string; binaryPath: string; dataRoot: string; environment: Readonly<Record<string, string | undefined>> }>,
  report: (line: string) => void,
  spawn: typeof spawnSync = spawnSync,
): void {
  if (!["127.0.0.1", "[::1]", "localhost"].includes(new URL(hub.origin).hostname)) throw new Error("Test people exist on loopback Hubs only");
  for (const person of DEV_HUB_TEST_PEOPLE_V1) {
    const result = spawn(hub.binaryPath, ["credential", "set", "--email", person.email, "--display-name", person.displayName], { env: { ...hub.environment, OS_HUB_DATA: hub.dataRoot }, input: person.password, encoding: "utf8", timeout: 60_000 });
    if (result.status !== 0) throw new Error(`Test account ${person.email} was not created (status ${result.status ?? result.signal}): ${String(result.stderr ?? "").replaceAll(person.password, "***").trim().slice(0, 300)}`);
    report(`[dev-local-hub] test account ready: ${person.email}`);
  }
}
