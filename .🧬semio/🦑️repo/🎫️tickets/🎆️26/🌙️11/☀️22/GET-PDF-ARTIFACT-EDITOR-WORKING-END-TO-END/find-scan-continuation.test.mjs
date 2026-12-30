import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";

const cases = JSON.parse(readFileSync(new URL("./find-scan-continuation-vectors.json", import.meta.url), "utf8"));
for (const vector of cases) {
  test(vector.title, () => {
    const { active, incoming, complete, source, scanned } = vector;
    const advance = active !== null && active === incoming && source === "same";
    const next = advance && !complete ? active.replace(/:(\d+)$/, (_, sequence) => ":" + (Number(sequence) + 1)) : null;
    assert.equal(scanned + (advance ? 32 : 0), vector.expectedScanned);
    assert.equal(advance ? next : active, vector.expectedActive);
  });
}

test("editor and reader route each deferred search slice through its owned cursor", () => {
  const index = readFileSync("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/🗂️index/🦀️.rs", "utf8");
  const work = readFileSync("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🫧️transient/🧵️work/🦀️.rs", "utf8");
  const reader = readFileSync("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🫧️transient/🔭️reader/🦀️.rs", "utf8");
  assert.match(index, /scan.continuation == Some\(cursor\)/);
  assert.match(index, /scan.continuation = next/);
  const continuation = work.match(/pub\(crate\) fn search_continuation[\s\S]*?\n}\n/)[0];
  assert.match(continuation, /Effect::DispatchAction\s*\{\s*req: semio_plugin::RequestId\(SEARCH_CONTINUATION_REQUEST\),\s*action: page::CONTINUE_FIND.into\(\),\s*args: Some\(args\)/);
  assert.match(continuation, /\("text".into\(\), DslValue::String\(cursor.wire\(\)\)\)/);
  assert.doesNotMatch(continuation, /windowId|windowKindId|window_action/);
  assert.match(work, /FindContinuation::from_wire/);
  assert.match(work, /page::continue_document_search/);
  assert.match(index, /index.continue_search/);
  assert.match(reader, /if input.command.action == page::CONTINUE_FIND/);
  assert.match(reader, /return Ok\(view_navigation_step/);
  assert.match(work, /let mut bodies = vec!\[page::VIEW_CONTROLS_BODY_KEY.into\(\)\];\s*if update.visible \{ bodies.push\(page::BODY_KEY.into\(\)\); \}/);
  assert.doesNotMatch(work + reader, /action == "set-query"[^\n]*continue/);
});

test("PDF continuations are view-only app commands across editors and reader", () => {
  const pdf17 = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base";
  const read = (suffix) => readFileSync(pdf17 + suffix, "utf8");
  const windows = read("/✏️editor/🖼️page/🪟️windows/🦀️.rs");
  const controls = read("/✏️editor/🖼️page/🧭️view-controls/🦀️.rs");
  const editor = read("/✏️editor/🦀️.rs");
  const kit17 = read("/✏️editor/🧰️kit/🧾️pdf17/🦀️.rs");
  const kit14 = read("/✏️editor/🧰️kit/🧾️pdf14/🦀️.rs");
  const viewer = read("/👁️viewer/🦀️.rs");
  const reader = read("/✏️editor/🫧️transient/🔭️reader/🦀️.rs");
  const canvas14 = readFileSync("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/4️⃣1.4/🪆️subsets/🧱️base/✏️editor/🖼️page/🔭️canvas/🦀️.rs", "utf8");
  const declaration = windows.match(/pub fn find_continuation_command\(\)[\s\S]*?\n}\n/)[0];
  assert.match(declaration, /CommandDefinition::bounded_catalog\(CONTINUE_FIND,[^\n]*ActionKind::View\)/);
  assert.match(declaration, /ActionArgDef::text\("text",[^\n]*\.min_length\(3\)\.required\(\)/);
  assert.match(declaration, /definition\.in_palette = false/);
  assert.match(declaration, /definition\.semantics\.execution\.view_only = true/);
  assert.match(declaration, /definition\.semantics\.execution\.interactive_job = semio_plugin::InteractiveJobClassification::Migrated/);
  assert.match(windows, /definition\.actions\.extend\(view_action_definitions\(\)\.into_iter\(\)\.filter\(\|action\| action\.id != CONTINUE_FIND\)\)/);
  assert.match(controls, /actions: view_action_definitions\(\)\.into_iter\(\)\.filter\(\|action\| action\.id != CONTINUE_FIND\)\.collect\(\)/);
  assert.match(windows, /builder\.command\(find_continuation_command\(\)\)/);
  for (const variant of [editor, kit17]) assert.match(variant, /page::edit_commands_with\(builder\)/);
  assert.match(canvas14, /builder\.command\(page::find_continuation_command\(\)\)/);
  assert.match(kit14, /canvas::edit_commands_with\(builder\)/);
  assert.match(viewer, /definition\.commands\.push\(page::find_continuation_command\(\)\)/);
  assert.match(reader, /let mut definition = page::window_definition\(\)/);
});
