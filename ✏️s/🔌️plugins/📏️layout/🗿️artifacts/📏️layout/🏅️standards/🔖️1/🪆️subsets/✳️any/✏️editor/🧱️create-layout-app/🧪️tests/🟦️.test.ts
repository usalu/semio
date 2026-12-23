import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import fixture from "./🔣️.json";

const source = readFileSync(new URL("../🦀️.rs", import.meta.url), "utf8");
const ids = (text: string, pattern: RegExp) => Array.from(text.matchAll(pattern), row => row[1]!);

test("shared mutations are app commands and gesture actions belong to their window", () => {
  const references = (kind: string) => {
    const group = source.match(new RegExp(String.raw`\.window_kind_action_refs\((?:preview::)?LAYOUT_PLAY_WINDOW_${kind},\s*vec!\[([\s\S]*?)\]\)`))?.[1];
    expect(group).toBeDefined();
    return ids(group!, /"([^"]+)"\.into\(\)/g);
  };
  const blueprint = references("BLUEPRINT");
  const preview = references("PREVIEW");
  const actions = ids(source, /\.(?:mutation|action_with\(layout_internal_action|action_with\(ActionDefinition \{[^\n]*?ActionDefinition::new)\("([^"]+)"/g);
  const zoom = readFileSync(new URL("../../🎭️modes/✏️edit/🪟️windows/🔭️zoom/🦀️.rs", import.meta.url), "utf8");
  for (const name of ids(source, /\.action_with\(edit::windows::zoom::(\w+)\(\)\)/g)) {
    const constant = zoom.match(new RegExp(String.raw`fn ${name}\(\)[\s\S]*?ActionDefinition::new\((\w+),`))![1]!;
    actions.push(zoom.match(new RegExp(String.raw`const ${constant}: &str = "([^"]+)"`))![1]!);
  }
  const zoomView = readFileSync(new URL("../../🎮️commands/🔍️zoom-view/🦀️.rs", import.meta.url), "utf8");
  actions.push(...ids(zoomView, /\("(zoom\w+)", "/g));
  actions.push(...ids(source.match(/let inputs = \[([^\n]*)\];/)![1]!, /\("(\w+)", "/g));
  const commands = ids(source, /\.(?:(?:mutation|shell)_command|command\((?:layout_internal_command|[^\n]*?CommandDefinition::bounded_catalog))\("([^"]+)"/g);
  const db = new Database(":memory:");
  try {
    db.run("create table actions(id text); create table commands(id text); create table refs(window text, id text)");
    for (const id of actions) db.run("insert into actions values(?)", [id]);
    for (const id of commands) db.run("insert into commands values(?)", [id]);
    for (const [window, refs] of [[fixture.window, blueprint], [fixture.preview, preview]] as const) {
      for (const id of refs) db.run("insert into refs values(?,?)", [window, id]);
      const shared = db.query("select id from refs where window = ? and id in (select value from json_each(?)) order by rowid").all(window, JSON.stringify(fixture.sharedActions));
      expect(shared).toEqual(fixture.sharedActions.map(id => ({ id })));
    }
    expect(blueprint).toEqual([...fixture.actions, ...fixture.sharedActions, ...fixture.blueprintActions, ...fixture.inputActions]);
    expect(preview).toEqual(fixture.sharedActions);
    expect(db.query("select id from refs where id not in (select id from actions)").all()).toEqual([]);
    expect(db.query("select id from commands intersect select id from actions").all()).toEqual([]);
    for (const id of fixture.commands) expect(db.query("select id from commands where id=?").all(id)).toEqual([{ id }]);
  } finally {
    db.close();
  }
  const menu = readFileSync(new URL("../../📋️ui-values-and-context-menus/🦀️.rs", import.meta.url), "utf8");
  expect(ids(menu, /\.command(?:_args)?\("([^"]+)"/g)).toContain(fixture.contextMenuCommand);
  const editor = readFileSync(new URL("../../🦀️.rs", import.meta.url), "utf8");
  expect(editor).toContain('"patchDocument" as "' + fixture.handler + '"');
});

test("preflight addresses the focused layout canvas or available authoring window", () => {
  const oracle = new Database(":memory:");
  try {
    const target = oracle.query(`
      select json_extract(value, '$[0]') as id
      from json_each(?1)
      where json_extract(value, '$[1]') in (?2, ?3)
      order by json_extract(value, '$[0]') = ?4 desc, json_extract(value, '$[1]') = ?2 desc, key
      limit 1`);
    for (const row of fixture.preflightTargets) {
      expect(target.get(JSON.stringify(row.windows), fixture.window, fixture.preview, row.focused))
        .toEqual(row.target === null ? null : { id: row.target });
    }
  } finally {
    oracle.close();
  }
});
