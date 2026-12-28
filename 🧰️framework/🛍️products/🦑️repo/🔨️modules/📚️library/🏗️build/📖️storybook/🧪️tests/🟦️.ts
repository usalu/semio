/** 🧪️ The Storybook dev server watches with native events on a host and polls only inside a devcontainer; polling a whole repository costs one stat watcher per file. */
import { expect, test } from "bun:test";
import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { storybookCacheEnvironmentV1, storybookPollingDefaultV1 } from "../🏃️execution/🟦️.ts";

const fixture = JSON.parse(readFileSync(fileURLToPath(new URL("./🔣️.json", import.meta.url)), "utf8")) as { schemaVersion: number; cases: { id: string; environment: Record<string, string>; expected: string }[] };

test("polling defaults follow the container flag only", () => {
  expect(fixture.schemaVersion).toBe(1);
  for (const row of fixture.cases) expect(storybookPollingDefaultV1(row.environment), row.id).toBe(row.expected);
});

test("the installed Storybook keeps its cache in the owned folder, not below node_modules", () => {
  const directory = mkdtempSync(join(tmpdir(), "storybook-cache-"));
  try {
    const source = 'import { resolvePathInStorybookCache } from "storybook/internal/common"; process.stdout.write(resolvePathInStorybookCache("dev-server"));';
    const child = Bun.spawnSync([process.execPath, "-e", source], { cwd: fileURLToPath(new URL("../../../../../../../../", import.meta.url)), env: { ...process.env, ...storybookCacheEnvironmentV1(directory) } });
    expect(child.stdout.toString(), child.stderr.toString()).toStartWith(join(directory, "storybook"));
    expect(storybookCacheEnvironmentV1(directory).SEMIO_VITE_CACHE_DIRECTORY).toBe(directory);
  } finally {
    rmSync(directory, { recursive: true, force: true });
  }
});
