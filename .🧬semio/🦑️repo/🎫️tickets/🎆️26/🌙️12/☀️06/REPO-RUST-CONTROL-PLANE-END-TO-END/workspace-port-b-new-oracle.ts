import { mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, statSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, relative } from "node:path";

const authoring = "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️authoring";
const { newScaffoldDestinationV1 } = await import(join(authoring, "🎮️command/🟦️.ts"));
const { newScaffoldArtifactTree, newScaffoldStandardTree } = await import(join(authoring, "🗿️artifact-tree/🟦️.ts"));
const vectors = JSON.parse(readFileSync(join(authoring, "🎮️command/🧪️tests/🧫️fixtures/🔣️.json"), "utf8")).vectors as { kind: "artifact" | "standard" | "subset"; owner: string; newDirectory: string }[];

const root = mkdtempSync(join(tmpdir(), "semio-new-oracle-"));
const list = (directory: string): string[] => readdirSync(directory, { withFileTypes: true }).flatMap((entry) => entry.isDirectory() ? list(join(directory, entry.name)) : [join(directory, entry.name)]);
const snapshot = (): Record<string, string> => Object.fromEntries(list(root).map((path) => [relative(root, path).replaceAll("\\", "/"), readFileSync(path, "utf8")]).sort(([left], [right]) => (left < right ? -1 : 1)));
try {
  mkdirSync(join(root, "owners/🔌️neutral/🗿️artifacts/🧾️json"), { recursive: true });
  mkdirSync(join(root, "owners/🔌️neutral/🗿️artifacts/🧾️json/🏅️standards/🔖️1"), { recursive: true });
  writeFileSync(join(root, "owners/🔌️neutral/.keep"), "");
  const destinations = vectors.filter((row) => row.kind !== "subset" || true).map((row) => {
    try { return { ...row, destination: newScaffoldDestinationV1(root, row.kind, row.owner, row.newDirectory), error: null }; }
    catch (error) { return { ...row, destination: null, error: (error as Error).message }; }
  });
  const extra = [
    { kind: "artifact", owner: "owners/missing", newDirectory: "🧾️json" },
    { kind: "artifact", owner: "owners/🔌️neutral/.keep", newDirectory: "🧾️json" },
    { kind: "standard", owner: "owners/🔌️neutral/🗿️artifacts/🧾️json", newDirectory: "1" },
    { kind: "standard", owner: "owners/🔌️neutral/🗿️artifacts/🧾️json", newDirectory: "🔖️2" },
  ].map((row) => { try { return { ...row, destination: newScaffoldDestinationV1(root, row.kind as "artifact", row.owner, row.newDirectory), error: null }; } catch (error) { return { ...row, destination: null, error: (error as Error).message }; } });
  const trees: Record<string, unknown> = {};
  for (const [kind, destination, build] of [["artifact", "owners/🔌️neutral/🗿️artifacts/🧾️new", newScaffoldArtifactTree], ["standard", "owners/🔌️neutral/🗿️artifacts/🧾️json/🏅️standards/🔖️7", newScaffoldStandardTree]] as const) {
    const dry = build(root, destination, true);
    const before = Object.keys(snapshot()).length;
    const first = build(root, destination, false);
    const files = Object.fromEntries(Object.entries(snapshot()).filter(([path]) => path.startsWith(destination + "/")));
    const second = build(root, destination, false);
    trees[kind] = { destination, dry, first, second, files, untouchedByDry: before >= 0 };
  }
  console.log(JSON.stringify({ schema: "semio.framework.repo.scaffold-oracle/v1", destinations: [...destinations, ...extra], trees }, null, 2));
} finally { rmSync(root, { recursive: true, force: true }); }
