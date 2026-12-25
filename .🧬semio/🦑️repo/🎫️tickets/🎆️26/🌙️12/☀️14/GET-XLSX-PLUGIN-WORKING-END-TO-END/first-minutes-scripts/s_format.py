exec(open("apply.py", encoding="utf-8").read())
CF = X + "🎨️cell-format/🦀️.rs"
text = open(f"{N}/{CF}", encoding="utf-8").read()
start = text.index("    let option = |key: &str,")
end = text.index("    let code = code_of(&look);")
new = '''    let option = |key: &str, en: &'static str, de: &'static str, icon: &str, pressed: Option<bool>, property: &str, value: Option<&str>| WindowEngagementOption {
        id: format!("xlsx-format/{window}/{key}"), label: Some(say(locale, en, de).into()), icon_id: Some(icon.into()), pressed, disabled: locked.then_some(true), action: Some(action(property, value)),
    };
    let toggle = |key: &str, en: &'static str, de: &'static str, icon: &str, on: bool, property: &str| option(key, en, de, icon, Some(on), property, Some(if on { "0" } else { "1" }));
    let aligned = |key: &str, en: &'static str, de: &'static str, icon: &str, property: &str, held: Option<&str>, value: &str| option(key, en, de, icon, Some(held == Some(value)), property, Some(value));
    let horizontal = look.horizontal.as_deref();
    let vertical = Some(look.vertical.as_deref().unwrap_or("bottom"));
    let run = |key: &str, en: &'static str, de: &'static str, icon: &str, command: &str| WindowEngagementOption {
        id: format!("xlsx-format/{window}/{key}"), label: Some(say(locale, en, de).into()), icon_id: Some(icon.into()), pressed: None, disabled: None, action: Some(ActionDescriptor { controller_id: controller.into(), action: command.into(), args: None }),
    };
    let groups = [
        vec![run("undo", "Undo (mod+z)", "Rückgängig (mod+z)", "undo-2", "undo"), run("redo", "Redo (mod+y)", "Wiederholen (mod+y)", "redo-2", "redo")],
        vec![
            toggle("bold", "Bold (mod+b)", "Fett (mod+b)", "bold", look.font.bold, "bold"),
            toggle("italic", "Italic (mod+i)", "Kursiv (mod+i)", "italic", look.font.italic, "italic"),
            toggle("underline", "Underline (mod+u)", "Unterstrichen (mod+u)", "underline", look.font.underline, "underline"),
        ],
        vec![
            aligned("left", "Align left", "Linksbündig", "align-left", "horizontal", horizontal, "left"),
            aligned("center", "Center", "Zentriert", "align-center", "horizontal", horizontal, "center"),
            aligned("right", "Align right", "Rechtsbündig", "align-right", "horizontal", horizontal, "right"),
        ],
        vec![
            run("sort-ascending", "Sort ascending", "Aufsteigend sortieren", "sort-ascending", "sort-ascending"),
            run("sort-descending", "Sort descending", "Absteigend sortieren", "sort-descending", "sort-descending"),
            run("filter", "Filter (mod+shift+l)", "Filtern (mod+shift+l)", "filter", "filter-toggle"),
        ],
        vec![
            toggle("strike", "Strikethrough (mod+5)", "Durchgestrichen (mod+5)", "strikethrough", look.font.strike, "strike"),
            aligned("top", "Align top", "Oben ausrichten", "align-top", "vertical", vertical, "top"),
            aligned("middle", "Align middle", "Mittig ausrichten", "align-middle", "vertical", vertical, "center"),
            aligned("bottom", "Align bottom", "Unten ausrichten", "align-bottom", "vertical", vertical, "bottom"),
            toggle("wrap", "Wrap text", "Textumbruch", "wrap-text", look.wrap, "wrap"),
        ],
        vec![
            option("outdent", "Decrease indent", "Einzug verkleinern", "indent-decrease", None, "indent", Some("-1")),
            option("indent", "Increase indent", "Einzug vergrößern", "indent-increase", None, "indent", Some("1")),
            option("more-decimals", "More decimals", "Mehr Dezimalstellen", "decimals-increase", None, "decimals", Some("1")),
            option("fewer-decimals", "Fewer decimals", "Weniger Dezimalstellen", "decimals-decrease", None, "decimals", Some("-1")),
            option("clear", "Clear formats", "Formate löschen", "eraser", None, "clear", None),
        ],
    ];
    let separator = |at: usize| WindowEngagementOption { id: format!("xlsx-format/{window}/separator-{at}"), label: None, icon_id: None, pressed: None, disabled: None, action: None };
    let options = groups.into_iter().enumerate().flat_map(|(at, group)| (at > 0).then(|| separator(at)).into_iter().chain(group)).collect::<Vec<_>>();
'''
edit(CF, text[start:end], new)
T = X + "🎨️cell-format/🧪️tests/🦀️.rs"
edit(T, 'for (locale, label) in [(Locale::En, "Underline (U)"), (Locale::De, "Unterstrichen (U)")] {', 'for (locale, label) in [(Locale::En, "Underline (mod+u)"), (Locale::De, "Unterstrichen (mod+u)")] {')
edit(T, """    let bold = options.into_iter().find(|option| option.id == "xlsx-format/w/bold").unwrap();""", """    let separators = options.iter().filter(|option| option.action.is_none()).count();
    assert_eq!(separators, 5, "six visible groups");
    for option in options.iter().filter(|option| option.action.is_some()) {
        assert!(option.icon_id.is_some() && option.label.is_some(), "{}: an icon and a name", option.id);
    }
    let bold = options.into_iter().find(|option| option.id == "xlsx-format/w/bold").unwrap();""")
