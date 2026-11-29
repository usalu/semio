import glob, re, sys
R = 'let rows = map.get("spatial.shape").expect("the addressed bucket is keyed by its model definition id");\n'
def sub(path_glob, pairs):
    for p in glob.glob(path_glob):
        s = open(p).read()
        for a, b in pairs:
            if a not in s:
                print("MISS", p, a[:60]); continue
            s = s.replace(a, b)
        open(p, "w").write(s)
PATCH = 'let patch = &rows.modified[0].patch;\n'
sub("*create-*-model/🧪️tests/*/🦀️.rs", [('let handle = slot.as_ref().expect(', 'let handle = slot.child.as_ref().expect(')])
sub("*delete-*-model/🧪️tests/*/🦀️.rs", [('assert!(slot.is_none(), ', 'assert!(slot.child.is_none(), ')])
sub("🧹delete-drawing/🧪️tests/🚫️removes-drawing-1/🦀️.rs", [('assert!(list.values.is_empty(), "delete-drawing emits the WHOLE post-state list — empty here — rather than a removed-id delta");',
  'assert!(list.removed.len() == 1 && list.removed[0].id == "cad-drawing-1" && list.inserted.is_empty() && list.moved.is_empty(), "delete-drawing emits a positional removal of the drawing child and nothing else");')])
sub("👁️change-reference-hidden/🧪️tests/🙈️hides/🦀️.rs", [(
 '    assert!(rows[0].hidden, "the emitted bucket carries the whole post-patch reference row");\n    assert!(rows[0].locked, "the emitted row keeps every field the mutation did not address");',
 '    '+PATCH+'    assert_eq!(patch.hidden, Some(true), "the emitted patch carries the new hidden flag");\n    assert!(patch.locked.is_none() && patch.origin.is_none() && patch.width_world.is_none(), "the emitted patch leaves every field the mutation did not address untouched");')])
sub("🔒change-reference-locked/🧪️tests/🔓️unlocks/🦀️.rs", [(
 '    assert!(!rows[0].locked, "the emitted bucket carries the whole post-patch reference row");',
 '    '+PATCH+'    assert_eq!(patch.locked, Some(false), "the emitted patch carries the new locked flag");\n    assert!(patch.hidden.is_none() && patch.origin.is_none() && patch.width_world.is_none(), "the emitted patch leaves every field the mutation did not address untouched");')])
sub("📏change-reference-width/🧪️tests/↔️widens/🦀️.rs", [(
 '    assert_eq!(rows[0].width_world, 12.0, "the emitted bucket carries the whole post-patch reference row");\n    assert_eq!(rows[0].scale, Some(1.5), "the emitted row keeps the scale factor the mutation did not address");',
 '    '+PATCH+'    assert_eq!(patch.width_world, Some(12.0), "the emitted patch carries the new world width");\n    assert!(patch.scale.is_none(), "the emitted patch leaves the scale factor the mutation did not address untouched");')])
sub("📍move-reference/🧪️tests/📍️moves/🦀️.rs", [(
 '    assert_eq!(rows[0].origin, [1.0, 2.0, 3.0], "the emitted bucket carries the whole post-patch reference row");\n    assert_eq!(rows[0].width_world, 8.0, "the emitted row keeps the world width the mutation did not address");',
 '    '+PATCH+'    assert_eq!(patch.origin, Some([1.0, 2.0, 3.0]), "the emitted patch carries the new origin");\n    assert!(patch.width_world.is_none(), "the emitted patch leaves the world width the mutation did not address untouched");')])
sub("🖇️replace-reference-media/🧪️tests/🖼️reattaches/🦀️.rs", [(
 '    assert_eq!(rows[0].media_kind, "drawing", "the emitted bucket carries the whole post-patch reference row");\n    assert_eq!(rows[0].width_world, 8.0, "the emitted row keeps the placement fields the media bundle does not own");',
 '    '+PATCH+'    assert_eq!(patch.media_kind.as_deref(), Some("drawing"), "the emitted patch carries the new media kind");\n    assert!(patch.width_world.is_none() && patch.origin.is_none() && patch.hidden.is_none() && patch.locked.is_none(), "the emitted patch leaves the placement fields the media bundle does not own untouched");')])
sub("📎replace-references/🧪️tests/🔄️swaps/🦀️.rs", [(
 '    assert_eq!(rows.len(), 1, "replace-references emits the payload list verbatim as the bucket\'s new value");\n    assert_eq!(rows[0].id, "ref-2", "the emitted bucket is the payload list, not a merge with BASE");',
 '    assert!(rows.removed.len() == 1 && rows.removed[0].id == "ref-1" && rows.modified.is_empty(), "replace-references removes the BASE row positionally");\n    assert!(rows.inserted.len() == 1 && rows.inserted[0].row.id == "ref-2", "replace-references inserts the payload row, not a merge with BASE");')])
