import fs from "node:fs";
const rust = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🎞️media/🧪️tests/🎟️publication/🦀️.rs";
const neutral = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🎞️media/🧪️tests/🎟️publication/selected-descriptor.json";
const original = fs.readFileSync(rust, "utf8");
if (original.includes("fn original_selected_descriptor_matches_wire_and_uses_paid_storage") || fs.existsSync(neutral)) throw Error("selected descriptor test is already mounted");
const entries = [
  {
    "id": "note-港",
    "filename": "résumé.txt",
    "maximum": false,
    "wire": [
      1,
      8,
      110,
      111,
      116,
      101,
      45,
      230,
      184,
      175,
      0,
      1,
      2,
      3,
      4,
      5,
      6,
      7,
      8,
      9,
      10,
      11,
      12,
      13,
      14,
      15,
      16,
      17,
      18,
      19,
      20,
      21,
      22,
      23,
      24,
      25,
      26,
      27,
      28,
      29,
      30,
      31,
      12,
      114,
      195,
      169,
      115,
      117,
      109,
      195,
      169,
      46,
      116,
      120,
      116
    ]
  },
  {
    "id": "maximum",
    "filename": "maximum",
    "maximum": true,
    "wire": []
  }
];
const fixture = JSON.stringify(entries, null, 2) + "\n";
const addition = "\n#[test]\nfn original_selected_descriptor_matches_wire_and_uses_paid_storage() {\n    use semio_framework_value::retirement::controlled::ControlledRetirement;\n    use semio_plugin_decl_media::ArtifactMediaAttachmentMetadata;\n\n    let fixture: serde_json::Value = serde_json::from_str(include_str!(\"selected-descriptor.json\")).unwrap();\n    let stock = RetainedCloneGrant {\n        maximum_items: 65_536,\n        maximum_copy_bytes: 32_768,\n        maximum_capacity_bytes: 1 << 20,\n        maximum_release_bytes: 1 << 20,\n        maximum_depth: 4_096,\n    };\n    let mut caller = OriginalJobFixtureCaller::admit(OperationId(812), Generation(3), stock, now_us, 1500, 32768);\n    for row in fixture.as_array().unwrap() {\n        let expected = row[\"wire\"].as_array().unwrap().iter().map(|byte| byte.as_u64().unwrap() as u8).collect::<Vec<_>>();\n        let mut metadata = ArtifactMediaAttachmentMetadata {\n            id: row[\"id\"].as_str().unwrap().to_string(),\n            canonical_revision: std::array::from_fn(|index| index as u8),\n            filename: row[\"filename\"].as_str().unwrap().to_string(),\n        };\n        let mut output = Vec::new();\n        if row[\"maximum\"].as_bool().unwrap() {\n            metadata.id = \"港\".repeat(1365) + \"x\";\n            metadata.filename = \"😀\".repeat(1024);\n        }\n        let extent = if row[\"maximum\"].as_bool().unwrap() { 8229 } else { expected.len() };\n        let empty = RetainedCloneGrant { maximum_capacity_bytes: extent - 1, ..stock };\n        caller.turn(empty, |cx| {\n            let before = cx.retained_progress();\n            let (result, heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| metadata.advance_descriptor(&mut output, cx));\n            assert!(!result?);\n            assert_eq!(output.capacity(), 0);\n            assert_eq!((heap.requested_bytes, heap.released_bytes), (0, 0));\n            assert_eq!(before, cx.retained_progress());\n            Ok(())\n        }).unwrap();\n        let limited = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 35, ..stock };\n        let mut finished = false;\n        for _ in 0..1024 {\n            let prior = output.len();\n            finished = caller.turn(limited, |cx| {\n                let before = cx.retained_progress();\n                let (result, heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| metadata.advance_descriptor(&mut output, cx));\n                let progress = cx.retained_progress();\n                assert_eq!(heap.requested_bytes, progress.retained_capacity_bytes - before.retained_capacity_bytes);\n                assert_eq!(heap.released_bytes, 0);\n                assert_eq!(progress.copied_bytes - before.copied_bytes, (output.len() - prior) * 2);\n                result\n            }).unwrap();\n            if finished { break; }\n        }\n        assert!(finished);\n        assert_eq!(output.len(), extent);\n        if row[\"maximum\"].as_bool().unwrap() {\n            assert_eq!(&output[..3], &[1, 128, 32]);\n            assert_eq!(&output[3..4099], metadata.id.as_bytes());\n            assert_eq!(&output[4099..4131], &metadata.canonical_revision);\n            assert_eq!(&output[4131..4133], &[128, 32]);\n            assert_eq!(&output[4133..], metadata.filename.as_bytes());\n        } else {\n            assert_eq!(output, expected);\n        }\n        let mut close = ControlledRetirement::new((metadata, output)).unwrap_or_else(|_| panic!(\"selected metadata supports paid retirement\"));\n        for _ in 0..128 {\n            if close.terminal_is_empty() { break; }\n            caller.turn(stock, |cx| {\n                let demand = close.selected_demand(stock.maximum_copy_bytes)?;\n                let (step, heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| {\n                    close_original_effect_step(cx, demand, |effect| close.step(stock.maximum_copy_bytes, effect))\n                });\n                let progress = step?.progress();\n                assert_eq!((heap.requested_bytes, heap.released_bytes), (progress.retained_capacity_bytes, progress.released_bytes));\n                Ok(())\n            }).unwrap();\n        }\n        assert!(close.terminal_is_empty());\n    }\n    for _ in 0..128 {\n        if caller.terminal_is_empty() { break; }\n        caller.retire_step(stock).unwrap();\n    }\n    assert!(caller.terminal_is_empty());\n}\n";
if (process.argv.includes("--apply")) {
  fs.writeFileSync(neutral, fixture, { flag: "wx" });
  fs.writeFileSync(rust, original + addition);
}
console.log("Selected attachment: native paid descriptor fixture validated");
