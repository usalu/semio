"""Corrections to the mutations split that hunt.py found, applied to the assembly input before the base split. A fix whose
text is already there is skipped; a fix whose anchor is gone fails. Usage: fixes.py <input tree>"""
import os, sys

TREE = sys.argv[1]
M = '✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🧬️mutations'
PLAN = 'semio_s_artifact_stdio_xlsx_base_mutation_plan'
OPC = 'semio_s_artifact_stdio_xlsx_base_opc_diff'
FORMATS = 'semio_s_artifact_stdio_xlsx_base_cell_formats'
FIXES = [
    ('➕️insert-cells/🦀️.rs', 'canonical_edit::modified_parts(', PLAN + '::modified_parts('),
    ('🗃️data-region/📦️packages/🦀️rust/🦀️.rs', f'use {OPC}::insert_xml_part_diff;', f'use {OPC}::{{insert_xml_part_diff, remove_xml_part_diff, xml_part_positions}};'),
    ('🎨️set-cell-formats/🦀️.rs', '\nconst STYLES_CONTENT_TYPE: &str', '\npub const STYLES_CONTENT_TYPE: &str'),
    ('🎨️set-cell-formats/🧪️tests/🦀️.rs', 'use super::super::recalculation::apply_checked;', f'use super::super::recalculation::apply_checked;\nuse {FORMATS}::set_cell_formats::STYLES_CONTENT_TYPE;'),
]
for path, old, new in FIXES:
    target = f'{TREE}/{M}/{path}'
    if not os.path.exists(target):
        os.makedirs(os.path.dirname(target), exist_ok=True)
        with open(f'{M}/{path}', 'rb') as live, open(target, 'wb') as staged:
            staged.write(live.read())
    text = open(target, encoding='utf-8', newline='').read()
    crlf = '\r\n' in text
    plain = text.replace('\r\n', '\n')
    if new in plain:
        continue
    assert old in plain, (path, old)
    fixed = plain.replace(old, new)
    open(target, 'w', encoding='utf-8', newline='').write(fixed.replace('\n', '\r\n') if crlf else fixed)
    print('fixed', path)
