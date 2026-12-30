import { Database } from "bun:sqlite";
import { defaultShellState, reduce } from "@semio-tech/framework/shell";
import drafts from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🖥️shell/🧪️tests/🧪️semio-tech-framework-os-shell-reduce/drafts.json";
import expansion from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🖥️shell/🧪️tests/🧪️semio-tech-framework-os-shell-reduce/expansion.json";
import uvChoices from "../../../../../../../✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️retained-commands/🧪️tests/🧫️fixtures/uv-before-fill.json";
import offers from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🧫️fixtures/⏯️tool-run/🔣️.json";
import { test, expect } from "bun:test";
import { testWindowViewContext } from "../../../../../../../🧰️framework/🔨️modules/🛂️manifest/🧪️tests/🔬️window-view-context/🟦️.ts";
import { resolveWindowUtilityV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🚦️input-order/🖱️viewport/window-utility.ts";
import fixture from "../../../../../../../🧰️framework/🔨️modules/🛂️manifest/🧪️tests/🧫️fixtures/🔬️window-view-context/🔣️.json";

test("the manifest matches the SQL register oracle", testWindowViewContext);
for (const row of fixture.inputCases) test(row.windowId + " with " + row.tool, () => {
  const values: Record<string, string | null> = fixture.view.activeUtilityByWindowId;
  const utilityId = Object.hasOwn(values, row.windowId) ? values[row.windowId] : undefined;
  const readTool = () => ({ value: row.tool, pending: false, generation: 1, revision: 1 });
  expect(resolveWindowUtilityV1({surfaceId: row.windowId, utilityId, readTool}, row.windowId, "old", "idle")).toBe(row.input ?? "idle");
});

test("app offers follow app tool and mode order", () => {
  using db = new Database(":memory:");
  const offer = db.query("select d.value as tool from json_each(?) d left join json_each(?) m on m.value=d.value order by d.value is ? desc, m.key is null,m.key,d.key limit 1");
  for (const row of offers.readyTool) {
    const found = offer.get(JSON.stringify(row.declared), JSON.stringify(row.modeTools), row.activeTool) as { tool: string } | null;
    expect(found?.tool ?? null).toBe(row.expected);
  }
});

test("app and window draft projections match the event log", () => {
  using db = new Database(":memory:");
  db.run("create table events(owner text, name text, arg text, value integer)");
  const project = db.query(`with latest as (
    select owner,name,arg,value, row_number() over(partition by owner,name,arg order by rowid desc) as rank
    from events e where arg is not null and not exists(
      select 1 from events r where r.owner=e.owner and r.name=e.name and r.arg is null and r.rowid>e.rowid
    )
  ), args as (
    select owner,name,json_group_object(arg,value) as vals from latest where rank=1 group by owner,name
  )
  select owner,json_group_object(name,json(vals)) as data from args group by owner`);
  let state = defaultShellState();
  for (const {command} of drafts) {
    db.run("insert into events values (?,?,?,?)", [command.windowId ?? "", command.actionId ?? command.commandId, command.argId ?? null, command.value ?? null]);
    const result = reduce(state, command as Parameters<typeof reduce>[1], 1000);
    if (!result.ok) throw new Error(JSON.stringify(result.error));
    state = result.state;
    const rows = project.all() as {owner:string, data:string}[];
    const projection = Object.fromEntries(rows.map(row => [row.owner, JSON.parse(row.data)]));
    expect(state.stagedCommandArgs).toEqual(projection[""] ?? {});
    delete projection[""];
    expect(state.stagedActionArgs).toEqual(projection);
  }
});

test("a UV gesture preempts fill until cleared", () => {
  using db = new Database(":memory:");
  for (const row of uvChoices) {
    const readTool = () => ({ value: "fill", generation: 1, revision: 1, pending: false });
    const input = resolveWindowUtilityV1({ surfaceId: "uv", utilityId: row.utility, readTool }, "uv", null, "select");
    const reference = db.query("select coalesce(?, 'fill') as value").get(row.utility) as { value:string };
    expect(input).toBe(reference.value);
    expect(input === "fill").toBe(row.opensFill);
  }
});

test("an explicit collapse belongs to the addressed window", () => {
  using db = new Database(":memory:");
  db.run("create table pane(owner text, action text)");
  const query = db.query("select json_group_object(owner,action) as entries from pane where rowid in (select max(rowid) from pane group by owner)");
  let state = defaultShellState();
  for (const { command, windows } of expansion) {
    db.run("insert into pane values(?,?)", [command.windowId,command.actionId]);
    const result = reduce(state, command as Parameters<typeof reduce>[1], 1000);
    if (!result.ok) throw new Error(JSON.stringify(result.error));
    state = result.state;
    expect(state.actionPaneExpandedByWindow).toEqual(windows);
    expect(JSON.parse((query.get() as {entries:string}).entries)).toEqual(windows);
  }
});
