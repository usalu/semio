//! 🧫️ The canvas field over the framework's shared overlay corpus: keys, pointer and painting stay on the engine lines.
use super::*;
use serde_json::Value;

fn overlay(id: &str) -> Value {
    let corpus: Value = serde_json::from_str(include_str!("../../../../../../../../../../🔨️modules/🖱️ui/🎬️scene/🔤️text-overlay/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    let mut overlay = corpus["overlay"].clone();
    overlay["id"] = id.into();
    overlay["value"] = "ab cd\n\nef".into();
    overlay["lines"] = corpus["layout"].clone();
    overlay
}

fn plain() -> PointerModifiers {
    PointerModifiers::default()
}

#[test]
fn canvas_text_field_owns_keys_and_pointer_until_it_ends() {
    let mut input = InputState::<ActionDescriptor>::default();
    canvas_text_sync("draw", "canvas", Some(&overlay("keys")), [0.0, 0.0, 1.0], [0.0, 0.0, 800.0, 600.0], &mut input);
    assert!(canvas_text_active());
    assert!(canvas_text_button(410.0, 305.0, true, 0, false, 1_000.0, true, &mut input));
    assert!(canvas_text_button(410.0, 305.0, false, 0, false, 1_010.0, true, &mut input));
    let caret = canvas_text_quads("canvas", 0.0, true);
    assert_eq!(caret.len(), 1);
    assert_eq!(caret[0].0[0], [410.0, 300.0]);
    canvas_text_key(&KeyAction::ArrowDown, &plain(), &mut input);
    assert_eq!(canvas_text_quads("canvas", 0.0, true)[0].0[0], [410.0, 320.0]);
    assert_eq!(canvas_text_key(&KeyAction::Char("c".into()), &PointerModifiers { ctrl: true, ..plain() }, &mut input), CanvasTextKey::Consumed);
    canvas_text_key(&KeyAction::End, &PointerModifiers { shift: true, ..plain() }, &mut input);
    assert_eq!(canvas_text_key(&KeyAction::Char("c".into()), &PointerModifiers { ctrl: true, ..plain() }, &mut input), CanvasTextKey::Copy("d".into()));
    assert!(canvas_text_button(410.0, 305.0, true, 2, false, 4_000.0, true, &mut input), "a secondary press inside opens no canvas menu");
    assert_eq!(canvas_text_key(&KeyAction::ContextMenu, &plain(), &mut input), CanvasTextKey::Consumed);
    canvas_text_key(&KeyAction::Home, &plain(), &mut input);
    assert_eq!(canvas_text_quads("canvas", 10_000.0, false).len(), 1, "the caret shows where it moved");
    assert!((canvas_text_wake(10_000.0).unwrap() - 0.53).abs() < 1e-9, "one wake-up per blink change");
    assert!((canvas_text_wake(10_500.0).unwrap() - 0.03).abs() < 1e-9);
    assert!(canvas_text_quads("canvas", 10_600.0, false).is_empty(), "and blinks");
    assert!((canvas_text_wake(10_600.0).unwrap() - 0.46).abs() < 1e-9);
    canvas_text_focus(false);
    assert_eq!(canvas_text_wake(10_600.0), None, "no wake-up without focus");
    assert_eq!(canvas_text_quads("canvas", 10_600.0, false).len(), 1, "the caret holds still");
    canvas_text_focus(true);
    assert_eq!(canvas_text_quads("canvas", 10_600.0, true).len(), 1);
    assert_eq!(canvas_text_wake(10_600.0), None, "no wake-up under reduced motion");
    let field = canvas_text_accessibility().unwrap();
    assert_eq!((field.surface_id.as_str(), field.label.as_str(), field.value.as_str()), ("canvas", "Text", "ab cd\n\nef"));
    assert!(field.rect.is_some_and(|[x, y, width, height]| x == 400.0 && y == 300.0 && width == 30.0 && height == 80.0), "{:?}", field.rect);
    assert!(canvas_text_set_value("set", &mut input));
    assert_eq!(canvas_text_accessibility().unwrap().value, "set");
    assert!(canvas_text_over("canvas") && !canvas_text_over("other"));
    assert!(canvas_text_button(5.0, 5.0, true, 0, false, 5_000.0, true, &mut input));
    assert!(!canvas_text_active());
    assert_eq!(canvas_text_key(&KeyAction::Char("t".into()), &plain(), &mut input), CanvasTextKey::Ignored);
}

#[test]
fn canvas_text_field_refuses_a_paste_beyond_the_limit_as_a_whole() {
    let mut input = InputState::<ActionDescriptor>::default();
    let mut limited = overlay("limit");
    limited["limit"] = 12.into();
    canvas_text_sync("draw", "limit-canvas", Some(&limited), [0.0, 0.0, 1.0], [0.0, 0.0, 800.0, 600.0], &mut input);
    canvas_text_key(&KeyAction::End, &PointerModifiers { ctrl: true, ..plain() }, &mut input);
    assert!(canvas_text_insert(" pasted text", &mut input));
    assert_eq!(canvas_text_accessibility().unwrap().value, "ab cd\n\nef");
    assert!(canvas_text_stream_start(7, 1 << 20) && canvas_text_stream_chunk(7, "0123") && canvas_text_stream_end(7, true, &mut input));
    assert_eq!(canvas_text_accessibility().unwrap().value, "ab cd\n\nef", "a paged paste is all or nothing");
    assert!(canvas_text_insert("g", &mut input));
    assert_eq!(canvas_text_accessibility().unwrap().value, "ab cd\n\nefg");
    canvas_text_key(&KeyAction::Escape, &plain(), &mut input);
}

#[test]
fn tool_shortcut_keys_are_typed_into_an_open_field() {
    let fixture: Value = serde_json::from_str(include_str!("../../../../../🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🧵️text-draft/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    let mut published = overlay("tool-keys");
    published["value"] = "".into();
    let mut input = InputState::<ActionDescriptor>::default();
    canvas_text_sync("raster", "tool-keys", Some(&published), [0.0, 0.0, 1.0], [0.0, 0.0, 800.0, 600.0], &mut input);
    let mut typed = String::new();
    for key in fixture["toolKeys"].as_array().unwrap() {
        let key = key.as_str().unwrap();
        let action = if key == " " { KeyAction::Space(true) } else { KeyAction::Char(key.into()) };
        assert_eq!(canvas_text_key(&action, &plain(), &mut input), CanvasTextKey::Consumed, "{key:?}");
        typed.push_str(key);
    }
    assert_eq!(canvas_text_accessibility().map(|field| field.value), Some(typed));
}
