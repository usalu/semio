from pathlib import Path
import re

root = Path('✏️s/🔌️plugins/📕️norm/🗿️artifacts')
panels = list(root.glob('*/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/📚️catalogue/🦀️.rs'))
report_type = 'report: Option<&semio_s_plugin_norm_compliance::CheckReport>'
for path in panels:
    text = path.read_text()
    def signature(match):
        value = match.group(0)
        separator = ' ' if value.rstrip().endswith(',') else ', '
        return value + separator + report_type
    updated = re.sub(r'(?<=pub fn )render(?:_with_cases)?\([\s\S]*?(?=\) -> semio_plugin::UiAssemblyResult)', signature, text)
    updated = re.sub(r'(semio_s_plugin_norm_app_surface::render_catalogue(?:_with_case_browser)?(?:::<[^>]+>)?\([^\n]*?, windows)(\))', r'\1, report\2', updated)
    if updated != text:
        path.write_text(updated)
    editor = path.parents[2] / '🦀️.rs'
    text = editor.read_text()
    updated = re.sub(r'(catalogue_panel::render(?:_with_cases)?\([^\n]*)(\),?)$', r'\1, Some(host.report())\2', text, flags=re.M)
    if updated != text:
        editor.write_text(updated)
print('panels', len(panels))
