import sys
root=sys.argv[1]
P=root+"/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin"
def sub(path,old,new):
    s=open(path,encoding="utf-8").read()
    assert s.count(old)==1,(path,old,s.count(old))
    open(path,"w",encoding="utf-8").write(s.replace(old,new))
g=P+"/⏯️tool-run/🪧️panel-groups/🦀️.rs"
sub(g,"""    let trace = tree()
        .try_label(if locale == Locale::De { "Versuche" } else { "Attempts" })
        .map_err(|_| error("tool-run-panel.trace-label"))?
        .try_id(format!("{scope}.trace"))
        .map_err(|_| error("tool-run-panel.trace-id"))?
        .try_children(trace_rows)
        .map_err(|_| error("tool-run-panel.trace"))?
""","""    let attempts = if locale == Locale::De { "Versuche" } else { "Attempts" };
    let section = tree_section(Label(UiText::clipped(attempts)))
        .default_open(true)
        .try_id(format!("{scope}.attempts"))
        .map_err(|_| error("tool-run-panel.attempts-id"))?
        .try_children(trace_rows)
        .map_err(|_| error("tool-run-panel.attempts"))?
        .try_build()
        .map_err(|_| error("tool-run-panel.attempts-build"))?;
    let mut sections = BuiltChildren::default();
    sections.try_push(section).map_err(|_| error("tool-run-panel.trace"))?;
    let trace = tree()
        .try_label(attempts)
        .map_err(|_| error("tool-run-panel.trace-label"))?
        .try_id(format!("{scope}.trace"))
        .map_err(|_| error("tool-run-panel.trace-id"))?
        .try_children(sections)
        .map_err(|_| error("tool-run-panel.trace"))?
""")

t=P+"/🧪️tests/🔬️tool-run-part-1/📖️reader-windows-and-panel-fixtures/🦀️.rs"
sub(t,"""find_node(&panel, &format!("{scope}.trace")).expect("the attempts tree")["children"]""","""find_node(&panel, &format!("{scope}.attempts")).expect("the attempts section")["children"]""")
