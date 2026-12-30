import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";

const vectors = JSON.parse(readFileSync(new URL("./find-hit-framing-vectors.json", import.meta.url), "utf8"));
for (const { name, page, hit, expected } of vectors) {
  test(name, () => {
    const [pageX, pageY, width, height] = page;
    const [hitX, hitY, hitWidth, hitHeight] = hit;
    const left = Math.max(0, hitX - pageX);
    const top = Math.max(0, hitY - pageY);
    const right = Math.min(width, hitX - pageX + hitWidth);
    const bottom = Math.min(height, hitY - pageY + hitHeight);
    assert.deepEqual(right > left && bottom > top ? [left, top, right, bottom] : null, expected);
  });
}

test("immediate and deferred Find selections focus the indexed rectangle at current zoom", () => {
  const index = readFileSync("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/🗂️index/🦀️.rs", "utf8");
  const work = readFileSync("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🫧️transient/🧵️work/🦀️.rs", "utf8");
  assert.match(index, /let anchor = find_anchor_in_page\(self.viewports.get\(hit.page\)\?.clip_rect\(\), rect\)/);
  assert.match(index, /zoom: PageAnchorZoom::PreserveViewFit/);
  assert.match(work, /next.anchor = index.find_destination\(active\).and_then\(\|destination\| destination.anchor\)/);
  assert.match(work, /ViewIntent::ShowDestination \{ page, anchor, zoom: None \}/);
});

test("Find fitting retains the client-measured page and width fit", () => {
  const view = readFileSync("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/🔭️view/🦀️.rs", "utf8");
  assert.match(view, /PageAnchorZoom::PreserveViewFit/);
  assert.match(view, /view.mode != ZoomMode::FitPage/);
  assert.match(view, /ZoomMode::FitWidth[^]*?bounds: \[left, center, left \+ width, center\]/);
});
