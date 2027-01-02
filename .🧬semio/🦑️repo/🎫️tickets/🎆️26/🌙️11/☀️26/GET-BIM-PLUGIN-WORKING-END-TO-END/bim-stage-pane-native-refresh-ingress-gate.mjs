import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const ticket = path.dirname(fileURLToPath(import.meta.url));
const gen = path.join(ticket, "🗑️generated");
const source = path.join(gen, "bim-pane-disabled-boundary-native-labels");
const sourcePin = "95471fb22f4e16ba664623204e9a751267ea85bf961d37a44605082923dcae2e";
const out = path.join(gen, "bim-pane-native-refresh-ingress-gate-stage");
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
    change("/🎟️event-lift/🦀️.rs", s => {
        s = edit(s, "fn pane_refresh(value: &DslValue)", [
            "const PANE_REFRESH_OWNED_INGRESS_ENABLED: bool = false;",
            "",
            "fn pane_refresh(value: &DslValue)",
        ].join("\n"));
        s = edit(s, '"pane-refresh" => ev::Event::PaneRefresh(pane_refresh(val)?),', [
            '"pane-refresh" => {',
            '            if !PANE_REFRESH_OWNED_INGRESS_ENABLED { return Err(outside()); }',
            '            ev::Event::PaneRefresh(pane_refresh(val)?)',
            '        },',
        ].join("\n"));
        s = edit(s, '        let event = event_from_value(&DslValue::from(&wire)).unwrap();\n        let ev::Event::PaneRefresh(event) = event else { panic!("typed pane refresh expected"); };',
            '        let event = pane_refresh(&DslValue::from(&wire["val"])).unwrap();');
        s = edit(s, '            assert!(event_from_value(&DslValue::from(&wire)).is_err(), "{path}");',
            '            assert!(pane_refresh(&DslValue::from(&wire["val"])).is_err(), "{path}");');
        return edit(s, '        wire["val"]["window"]["surface"]["extra"] = json!(true);\n        assert!(event_from_value(&DslValue::from(&wire)).is_err());',
            '        wire["val"]["window"]["surface"]["extra"] = json!(true);\n        assert!(pane_refresh(&DslValue::from(&wire["val"])).is_err());\n    }\n\n    #[test]\n    fn guarded_input_cannot_run_the_pane_decoder() {\n        let wire = event();\n        assert!(pane_refresh(&DslValue::from(&wire["val"])).is_ok());\n        assert!(event_from_value(&DslValue::from(&wire)).is_err());');
    }),
    change("/🪢️bridge/🦀️.rs", s => {
        const anchor = '        return Err(staging_fault("pane lifecycle poll ingress disabled").into());\n    }';
        return edit(s, anchor, anchor + '\n    if matches!(events.first(), Some(semio_plugin_abi::wasip2::exports::semio::framework::reactor::Event::PaneRefresh(_))) {\n        return Err(staging_fault("pane refresh poll ingress disabled").into());\n    }');
    }),
];
const review = JSON.stringify({ schema: "semio.bim.source-layer-review/v1", changes }, null, 2) + "\n";
fs.writeFileSync(path.join(out, "review.json"), review);
console.log(sha(review));
