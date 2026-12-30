import { expect, test } from "bun:test";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import vectors from "./ifc-earlier-description-cases.json";

if (process.env.IFC_DESCRIPTION_OWNER_PATCH === "1") {
  const { plugin } = await import("bun");
  const patch = await readFile(new URL("./ifc-earlier-description-owner.patch", import.meta.url), "utf8");
  plugin({ name: "description-owner-ticket-patch", setup(build) {
    build.onLoad({ filter: /name-owner\.ts$/u }, async args => {
      const marker = `--- a/${args.path.replace(process.cwd() + "/", "")}\n`;
      const start = patch.indexOf(marker);
      if (start < 0) return undefined;
      const end = patch.indexOf("\n--- a/", start + marker.length);
      const chunk = patch.slice(start, end < 0 ? undefined : end + 1).split("\n");
      const source = (await readFile(args.path, "utf8")).split("\n");
      const out: string[] = []; let cursor = 0, index = 2;
      while (index < chunk.length && chunk[index]) {
        const match = /^@@ -(\d+)(?:,\d+)? \+\d+(?:,\d+)? @@/u.exec(chunk[index++]!);
        if (!match) throw Error("bad owner patch hunk");
        const at = Number(match[1]) - 1;
        out.push(...source.slice(cursor, at)); cursor = at;
        while (index < chunk.length && !chunk[index]!.startsWith("@@ ")) {
          const line = chunk[index++]!;
          if (!line && index === chunk.length) break;
          const tag = line[0], body = line.slice(1);
          if (tag === " " || tag === "-") {
            if (source[cursor++] !== body) throw Error("owner patch preimage mismatch");
          }
          if (tag === " " || tag === "+") out.push(body);
          if (tag !== " " && tag !== "-" && tag !== "+") throw Error("bad owner patch line");
        }
      }
      out.push(...source.slice(cursor));
      return { contents: out.join("\n"), loader: "ts" };
    });
  }});
}

const standards = resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards");
const moduleAt = (path: string) => import(pathToFileURL(resolve(standards, path)).href);
for (const row of vectors.cases) test(`${row.edition} admits Description in the existing Name history`, async () => {
  const source = await readFile(row.fixture, "utf8");
  const is4 = row.edition === "IFC4";
  const base = is4 ? "4️⃣4/🪆️subsets/✳️any" : "🔖️2x3/🪆️subsets/🧱️base";
  const io = await moduleAt(`${base}/🚪️io/🟦️.ts`);
  const ownerModule = await moduleAt(`${base}/🚪️io/${is4 ? "name-owner.ts" : "🪟️details/name-owner.ts"}`);
  const model = is4 ? io.decodeIfc4(source) : io.decodeIfc2x3(source);
  const owner = is4 ? new ownerModule.Ifc4NameOwner(model) : new ownerModule.Ifc2x3NameOwner(model);
  const id = BigInt(row.entityId), revision = owner.revision;
  expect(typeof owner.setDescription).toBe("function");
  const change = owner.setDescription(revision, id, row.after);
  expect(change).toEqual({ id, field: "description", value: row.after });
  expect(owner.canUndo).toBe(true);
  expect(() => owner.setDescription(revision, id, "stale")).toThrow();
  for (const value of ["bad\ud800value"]) {
    const before = owner.revision;
    expect(() => owner.setDescription(before, id, value)).toThrow();
    expect(owner.revision).toBe(before);
  }
  expect(owner.setDescription(owner.revision, id, "x".repeat(20000)).value.length).toBe(20000);
  expect(owner.undo(owner.revision)).toEqual(change);
  expect(owner.undo(owner.revision)).toEqual({ id, field: "description", value: null });
  expect(owner.canUndo).toBe(false);
  expect(owner.redo(owner.revision)).toEqual(change);
  expect(owner.setName(owner.revision, id, "Altered Name")).toEqual({ id, value: "Altered Name" });
  expect(owner.undo(owner.revision)).toEqual({ id, value: row.edition === "IFC4" ? "NOTDEFINED" : "Placed Wall" });
  expect(owner.undo(owner.revision)).toEqual({ id, field: "description", value: null });
  expect(owner.canUndo).toBe(false);
  expect(owner.redo(owner.revision)).toEqual(change);
  expect(owner.redo(owner.revision)).toEqual({ id, value: "Altered Name" });
});
