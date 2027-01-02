import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const ticket = path.dirname(fileURLToPath(import.meta.url));
const gen = path.join(ticket, "🗑️generated");
const source = path.join(gen, "bim-pane-disabled-boundary-native-custody");
const sourcePin = "e6cc65011e738deaf71da1bcf9d048f76740a9eb80aa7c459256aab14472571e";
const out = path.join(gen, "bim-pane-native-lifecycle-event-label-stage");
const sha = bytes => Bun.SHA256.hash(bytes, "hex");
const bytes = fs.readFileSync(path.join(source, "review.json"));
assert.equal(sha(bytes), sourcePin);
const rows = JSON.parse(bytes.toString()).changes;

function edit(s, before, after) {
    assert.equal(s.split(before).length, 2, before);
    return s.replace(before, () => after);
}
function change(suffix, transform) {
    const row = rows.find(row => row.path.endsWith(suffix));
    assert(row, suffix);
    const original = fs.readFileSync(path.join(source, row.after));
    assert.equal(sha(original), row.after);
    const result = transform(original.toString());
    const after = sha(result);
    fs.writeFileSync(path.join(out, after), result);
    return { stage: "host", path: row.path, before: row.after, after, source: "object" };
}

fs.mkdirSync(out, { recursive: true });
const changes = [
    change("/🎭️exports/🦀️.rs", s => edit(s, 'Event::PaneRefresh(_)=>"pane-refresh",',
        'Event::PaneRefresh(_)=>"pane-refresh",Event::PanePollLifecycle(_)=>"pane-poll-lifecycle",')),
    change("/🎟️event-lift/🦀️.rs", s => edit(s, '"pane-refresh" => ev::Event::PaneRefresh(pane_refresh(val)?),',
        '"pane-refresh" => ev::Event::PaneRefresh(pane_refresh(val)?),\n        "pane-poll-lifecycle" => return Err(outside()),')),
];
const review = JSON.stringify({ schema: "semio.bim.source-layer-review/v1", changes }, null, 2) + "\n";
fs.writeFileSync(path.join(out, "review.json"), review);
console.log(sha(review));
