import { Database } from "bun:sqlite";
import { expect, test } from "bun:test";
import { mkdirSync, mkdtempSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { captureCheckoutSnapshotV1, withExistingCheckoutSnapshotV1 } from "../../../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import { assertFrozenBrowserWireV1 } from "../🤝️compatibility.ts";
import fixture from "./wire-fixture.json" with { type: "json" };

test("separately frozen releases may change rendering while retaining the complete wire contract", async () => {
  const generated = process.env.SEMIO_TEST_ARTIFACT_DIR;
  if (!generated) throw Error("Ticket artifacts required");
  const directory = realpathSync(mkdtempSync(join(generated, "wire-")));
  const workspace = join(directory, "w"), previousCache = process.env.SEMIO_LAND_CACHE;
  process.env.SEMIO_LAND_CACHE = join(directory, "c");
  const signal = new AbortController().signal;
  using db = new Database(":memory:");
  const put = (path: string, value: string) => {
    const file = join(workspace, path);
    mkdirSync(dirname(file), { recursive: true });
    writeFileSync(file, value);
  };
  const capture = () => captureCheckoutSnapshotV1({ workspace, entries: ["🧰️framework", "renderer.ts"], settle: false });
  const cut = (snapshot: Awaited<ReturnType<typeof capture>>) => ({ sourceRoot: snapshot.root, sourceDigest: snapshot.digest });
  try {
    for (const [index, path] of fixture.wireFiles.entries()) put(path, index === 1 ? "protocol 29" : "canonical wire input");
    put("renderer.ts", "old renderer");
    const component = await capture();
    await withExistingCheckoutSnapshotV1(workspace, component.root, signal, async () => {
      for (const testCase of fixture.cases) {
        const { path, previous, current, compatible } = testCase;
        const expected = db.query("SELECT CASE WHEN instr(?1,'/🧾️app-channel/')>0 THEN ?2 IS ?3 ELSE 1 END AS compatible").get(path, previous, current) as { compatible: number };
        expect(Boolean(expected.compatible)).toBe(compatible);
        put(path, current);
        const frontend = await capture();
        expect(frontend.digest).not.toBe(component.digest);
        const result = assertFrozenBrowserWireV1(cut(component), cut(frontend), signal);
        if (compatible) await result;
        else await expect(result).rejects.toThrow("frozen");
        if (previous === null) rmSync(join(workspace, path));
        else put(path, previous);
      }
    });
  } finally {
    if (previousCache === undefined) delete process.env.SEMIO_LAND_CACHE;
    else process.env.SEMIO_LAND_CACHE = previousCache;
    rmSync(directory, { recursive: true, force: true });
  }
}, 45_000);
