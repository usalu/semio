# Thumbnail page selection is not announced on its row

Read-only audit; no product edits, browser run, or Rust build.

In ✏️editor/🖼️page/🔭️view/🖼️thumbnails/🦀️.rs:114–150, the editor knows selected paper IDs and uses them to add move commands. Its primary page row has a localized page label and a go-to-page activation target, but does not publish whether that page belongs to the current object selection. The separate multi-select section says “Deselect page” or “Also select page”, but it is created only after a page is selected and has a separate, initially closed windowed section. A keyboard or screen-reader user traversing the primary page rows therefore cannot read their selection state from those rows. This is separate from activating a row with Enter or navigating with Tab. Navigation/current page and object selection are distinct; do not derive one from the other.

The contract's TreeItemProps.selected explicitly denotes a single-choice option (🧰️framework/🔨️modules/🖱️ui/🧬️contract/🧩️component/🌳️tree-props/🦀️.rs:125), while PDF page selection can include several pages. Reusing selected for this multi-selection would overstate that contract. The existing inspector choice_row handles multi-membership with a localized row description (“Selected” / “Not selected”, German equivalents) instead. A matching description for the thumbnail row is a narrow existing-contract option; whether a richer true multi-select semantic belongs in the shared UI contract requires a separate renderer-level design. Keep current page indication separate.

Detached source witness [pdf-thumbnail-selection-witness.mjs](pdf-thumbnail-selection-witness.mjs) checked the current production row and the existence of the distinct picker labels using `repo tools exec --light node -- <ticket>/pdf-thumbnail-selection-witness.mjs`: exit 0, run 20261228T065527165Z-19171-qm3w6p. This is a source contract witness of the present gap, not an end-to-end screen-reader or renderer test. It should be changed or removed when the row gains the description.

A focused red regression can be inserted beside `a_selected_page_opens_the_multi_page_actions_of_the_strip` in ✏️editor/🖼️page/🧪️tests/🔬️unit/🧭️navigation/🦀️.rs. It uses that module's real fixture and mounted tree builder, checks selected and unselected rows under both locales, and retires the actual built tree. It is staged only and is expected to fail until production publishes the indicated description:

```rust
#[test]
fn thumbnail_rows_announce_each_page_membership() {
    fn find<'a>(node:&'a semio_ui_contract::BuiltNode, key:&str)->Option<&'a semio_ui_contract::BuiltNode> {
        if node.key.as_str()==key { return Some(node); }
        node.children.iter().find_map(|child| find(child,key))
    }
    let snapshot=source(&fixture());
    assert!(snapshot.pages.len()>=2);
    let _arena=semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    for (locale, chosen, other) in [
        (semio_ui_locale::Locale::En,"Selected","Not selected"),
        (semio_ui_locale::Locale::De,"Ausgewählt","Nicht ausgewählt"),
    ] {
        let strip=render_thumbnail_strip_marked(
            &snapshot,&semio_plugin::TreeWindows::unhosted(),
            "s.stdio.pdf@1.7/*#editor",OBJECT_DOMAIN,locale,
            &["p0:paper".to_string()],&mut |_| None,&|_| Vec::new()
        ).unwrap();
        semio_plugin::artifact_app_laws::observe_and_retire_fixture_tree(
            semio_plugin::built_to_component_tree(strip),|root| {
                for (id,expected) in [("pdf-thumbnail-0",chosen),("pdf-thumbnail-1",other)] {
                    let row=find(root,id).expect("page row");
                    let semio_ui_contract::Component::TreeItem(props)=&row.component else { panic!("tree item") };
                    assert_eq!(props.description.as_ref().map(|value|value.as_str()),Some(expected));
                }
            }
        );
    }
}
```

This assertion needs a real Rust compile and test once scheduled. A complete fix should additionally check multi-selection transitions, both renderer accessibility trees and roving focus, and verify that the description is actually surfaced by each renderer; this source audit does not claim that result.

## Mounted follow-up

The reviewed row description and focused Rust regression are now mounted in the thumbnail renderer and navigation test paths above. The test covers no selection, one selected page, and two selected pages in both locales, and asserts the single-choice flag remains absent. The witness was updated to check the positive description anchors and passed via `repo tools exec --light node -- <ticket>/pdf-thumbnail-selection-witness.mjs`, run 20261228T065650629Z-36356-z1jvtr, exit 0. This source witness does not execute Rust or a renderer. The previously described red-only state and staged-only snippet above are historical; no Cargo or browser test was run in this tranche.

## Accessible-only label follow-up

React node-tree maps record.accessibility.label to ariaLabel, and Tree views passes it to the row. Expandable rows previously mixed props.description into their visible label; an explicit aria-label could also override that visible text's accessible name. WGPU contract accessibility projection prefers record.accessibility.label over the component label, while retained tree paint draws props.description visibly. The mounted row now leaves props.description and its single-choice flag absent. When at least one valid page paper is selected, it sets an explicit accessible label prefixed with the localized selected/not-selected state and followed by the normal page text. UiText::clipped_parts preserves the state at the front within the label bound. With no selected pages no explicit label is added, so the existing page label is used without repetitive visible or spoken state. This selection is not the active page.

The mounted regression now checks absent visible descriptions and selected flags, explicit localized labels for one- and two-page selections and their absence for empty selection. Updated source witness passed with `repo tools exec --light node -- <ticket>/pdf-thumbnail-selection-witness.mjs`, run 20261228T065959696Z-77995-omcw1p, exit 0. No native compiler or browser was run; live renderer behavior still requires its targeted tests.

## Stable localized name and journeys

The accessible name now starts with the existing localized page name and dimensions, followed by `: Selected` or `: Not selected` (German equivalents) whenever a page is selected. Peer text follows the membership state, keeping both the stable name and state inside the clipped accessible label. The mounted Rust test checks exact names against the row's visible label when the fixture has no peers. The earlier prefix wording above is superseded.

The keyboard accessibility journey asserts selected spoken names for both pages; the navigation sweep requires the complete selected page name; the mass journey expects the exact selected names after selection and rotation and explicitly permits only cleared or not-selected page-one names after reorder. The keyboard and reopen diagnostics also recognize or assert the complete allowed names. The focused source/vector witness passed under repo light node, run 20261228T070326994Z-30411-6phhuw. This is not a browser run, Rust compile, or end-to-end verification.
