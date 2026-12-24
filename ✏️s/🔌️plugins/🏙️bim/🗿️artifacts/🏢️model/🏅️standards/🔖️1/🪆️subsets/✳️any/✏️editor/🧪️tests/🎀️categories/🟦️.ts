/** 🎀️ Every window action of the BIM editor has exactly one category the shell's ribbon taxonomy labels. */
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";

const editor = join(import.meta.dir, "../..");
const read = (path: string) => readFileSync(join(editor, path), "utf8");
const taxonomy = read("../../../../../../../../../../🧰️framework/🔨️modules/🛂️manifest/📋️context-menu/🟦️.ts").split("const RIBBON_PARENT_CATEGORIES = [")[1]!.split("]")[0]!.match(/[a-z]+/g)!;
const manifest = read("📋️manifest/🦀️.rs");
const table = [...manifest.split("pub const ACTION_CATEGORIES")[1]!.split("\n];")[0]!.matchAll(/\("(\w+)", &\[([^\]]*)\]\)/g)].map((row) => [row[1]!, [...row[2]!.matchAll(/"(\w+)"/g)].map((id) => id[1]!)] as const);
const commands = [...manifest.matchAll(/\("(\w+)", "(?:document|transfer)"\)/g)].map((row) => row[1]!);
const actions = [...read("🦀️.rs").matchAll(/"(\w+)" as /g)].map((row) => row[1]!).filter((id) => !commands.includes(id));

test("every window action has exactly one category", () => expect(table.flatMap(([, ids]) => ids).sort()).toEqual([...actions].sort()));

test("the shell labels every category", () => expect(table.map(([category]) => category).filter((category) => !taxonomy.includes(category))).toEqual([]));

test("no utility blocks the window actions", () => expect(read("🪛️utilities/🦀️.rs")).toContain("allows_actions_while_active: true"));
