from pathlib import Path
import re

root = Path('✏️s/🔌️plugins/📕️norm/🗿️artifacts')
panels = list(root.glob('*/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/📚️catalogue/🦀️.rs'))
assert len(panels) == 15
for path in panels:
    text = path.read_text()
    signatures = re.findall(r'pub fn render(?:_with_cases)?\(([\s\S]*?)\) -> semio_plugin::UiAssemblyResult', text)
    assert signatures and all("report: Option<semio_s_plugin_norm_app_surface::CatalogueAssessment<'_>>" in s for s in signatures), path
    calls = re.findall(r'semio_s_plugin_norm_app_surface::render_catalogue(?:_with_case_browser)?(?:::<[^>]+>)?\([^\n]*', text)
    assert len(calls) == len(signatures) and all('windows, report)' in c for c in calls), path
    editor = path.parents[2] / '🦀️.rs'
    calls = re.findall(r'catalogue_panel::render(?:_with_cases)?\([^\n]*', editor.read_text())
    assert len(calls) == 1 and 'CatalogueAssessment { report: host.report(), settled: live.settled }' in calls[0], editor
print('15 family panels and editor report call sites verified')
