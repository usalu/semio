from pathlib import Path

root = Path('✏️s/🔌️plugins/📕️norm/🗿️artifacts')
panels = list(root.glob('*/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/📚️catalogue/🦀️.rs'))
assert len(panels) == 15
for path in panels:
    text = path.read_text()
    old = 'Option<&semio_s_plugin_norm_compliance::CheckReport>'
    new = "Option<semio_s_plugin_norm_app_surface::CatalogueAssessment<'_>>"
    assert old in text, path
    path.write_text(text.replace(old, new))
    editor = path.parents[2] / '🦀️.rs'
    text = editor.read_text()
    lines = text.splitlines(keepends=True)
    matching = [i for i, line in enumerate(lines) if 'catalogue_panel::render' in line and 'Some(host.report())' in line]
    assert len(matching) == 1 and 'let live =' in text, editor
    i = matching[0]
    lines[i] = lines[i].replace('Some(host.report())', 'Some(semio_s_plugin_norm_app_surface::CatalogueAssessment { report: host.report(), settled: live.settled })')
    editor.write_text(''.join(lines))
print('15 catalogue assessments wired')
