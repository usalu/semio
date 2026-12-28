/** ⌨️ One collision law for every app with keybindings: the declarations of all manifest sources, grouped per app surface, must leave each chord to one control, the shell's rows included. The rule is the shortcut catalogue's own. */
import { expect, test } from "bun:test";
import { Glob } from "bun";
import { fileURLToPath } from "node:url";
import { declareShortcutV1, shortcutConflictsV1, type ShortcutRowV1 } from "../../../🧰️framework/🔨️modules/🛂️manifest/⌨️shortcuts/🟦️.ts";
import shell from "../../../🧰️framework/🔨️modules/🛂️manifest/⌨️shortcuts/🔣️shell.json";

const PLUGINS = fileURLToPath(new URL("../../🔌️plugins", import.meta.url));
const TEXT = String.raw`"((?:[^"\\]|\\.)*)"`;
const DECLARATIONS: readonly RegExp[] = [new RegExp(String.raw`\.keybinding\(\s*${TEXT}\s*,\s*${TEXT}\s*\)`, "gu"), new RegExp(String.raw`\.keybinding_with_args\(\s*${TEXT}\s*,\s*${TEXT}\s*,\s*([^\n]*)\)`, "gu")];
const TABLE = /KEYBINDINGS\s*:[^=]*=\s*&?\[([\s\S]*?)\];/gu;
const PAIR = new RegExp(String.raw`\(\s*${TEXT}\s*,\s*${TEXT}\s*\)`, "gu");
const KEYS = new RegExp(String.raw`keys: Some\(\s*${TEXT}\s*(?:\.(?:into|to_string|to_owned)\(\))?\s*\)`, "gu");
const KEYED_ID = /(?:utility|tool|action)[A-Za-z_]*\(\s*"([A-Za-z0-9_.-]+)"|arm: Some\(\s*"([A-Za-z0-9_.-]+)"/u;

/** 📚️ Every literal declaration, one row per control, per app surface (`…/✏️editor`, `…/👁️viewer`, else the file). */
async function declaredByApp(): Promise<ReadonlyMap<string, ShortcutRowV1[]>> {
  const apps = new Map<string, ShortcutRowV1[]>();
  for await (const path of new Glob("**/*.rs").scan({ cwd: PLUGINS })) {
    if (/(^|\/)(target|node_modules|🧪️[^/]*|🧫️[^/]*)\//u.test(path)) continue;
    const source = await Bun.file(`${PLUGINS}/${path}`).text();
    const app = /^(.*?\/(?:✏️editor|👁️viewer))(?:\/|$)/u.exec(path)?.[1] ?? path;
    const declare = (keys: string, controlId: string): void => {
      const rows = apps.get(app) ?? [];
      apps.set(app, rows);
      declareShortcutV1(rows, { controlId, label: { en: controlId, de: controlId }, keys, topic: "edit", scope: "app", yields: false, contexts: [] });
    };
    for (const pattern of DECLARATIONS) for (const [, keys, action, args] of source.matchAll(pattern)) declare(keys!, args === undefined ? action! : `${action}:${args.trim()}`);
    for (const [, table] of source.matchAll(TABLE)) for (const [, keys, action] of table!.matchAll(PAIR)) declare(keys!, action!);
    for (const match of source.matchAll(KEYS)) {
      const id = KEYED_ID.exec(source.slice(match.index, match.index + 400));
      declare(match[1]!, id?.[1] ?? id?.[2] ?? `${path}:${match.index}`);
    }
  }
  return apps;
}

test("no app gives one chord to two controls, or to a shell control that does not yield", async () => {
  const apps = await declaredByApp();
  expect(apps.size).toBeGreaterThan(40);
  const shellRows = shell.map((row): ShortcutRowV1 => ({ controlId: row.controlId, label: { en: row.controlId, de: row.controlId }, keys: row.keys, topic: "application", scope: "shell", yields: row.yields, contexts: [] }));
  const conflicts = [...apps].flatMap(([app, rows]) => [false, true].flatMap((apple) => shortcutConflictsV1([...rows, ...shellRows], apple).filter((conflict) => !(conflict.first.startsWith("ui.") && conflict.second.startsWith("ui."))).map((conflict) => ({ app, ...conflict }))));
  expect(conflicts).toEqual([]);
});
