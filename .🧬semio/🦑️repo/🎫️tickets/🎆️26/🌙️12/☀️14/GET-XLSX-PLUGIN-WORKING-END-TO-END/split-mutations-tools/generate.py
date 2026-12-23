"""Generates the split-mutations stage from the effective source. Usage: python3 -I generate.py"""
import os, re, shutil, sys

Z = '/private/tmp/claude-501/s/738254330466/scratchpad'
R = '/Users/ueli/Documents/semio'
S = Z + '/split-mutations'
X = '✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx'
B = X + '/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base'
M = B + '/🧬️schema/🧬️mutations'
V = B + '/🧬️schema/🗣️vocabulary'

def effective(path):
    p = f'{Z}/integration-7/tree/{path}'
    return p if os.path.exists(p) else f'{R}/{path}'

def read(path):
    return open(effective(path), encoding='utf-8').read()

def write(path, text):
    for root, content in (('base', None), ('tree', text)):
        target = f'{S}/{root}/{path}'
        if root == 'base':
            if os.path.exists(effective(path)):
                os.makedirs(os.path.dirname(target), exist_ok=True)
                shutil.copyfile(effective(path), target)
            continue
        os.makedirs(os.path.dirname(target), exist_ok=True)
        open(target, 'w', encoding='utf-8').write(content)

def top_items(lines):
    items, i, start = [], 0, None
    while i < len(lines):
        line = lines[i]
        if line == '':
            i, start = i + 1, None
            continue
        if re.match(r'(//|#\[)', line):
            start = i if start is None else start
            i += 1
            continue
        first, j = (start if start is not None else i), i
        if not (re.search(r'[;}]\s*$', line) and line.count('{') == line.count('}')):
            while j + 1 < len(lines):
                j += 1
                if re.match(r'[}\)\]]', lines[j]):
                    break
        items.append((first, j, line))
        i, start = j + 1, None
    return items

def cut(text, wanted):
    lines = text.split('\n')
    taken, drop = [], set()
    for first, last, head in top_items(lines):
        if wanted(head):
            taken.append('\n'.join(lines[first:last + 1]))
            drop.update(range(first, last + 1))
    kept = [l for n, l in enumerate(lines) if n not in drop]
    return re.sub(r'\n{3,}', '\n\n', '\n'.join(kept)).rstrip() + '\n', taken

def unwrap(text):
    """`XlsxMutation::Variant(payload)` becomes `payload`; returns the payload type names."""
    types = []
    pattern = re.compile(r'XlsxMutation::(\w+)\(')
    while True:
        m = pattern.search(text)
        if not m:
            return text, types
        depth, i = 1, m.end()
        while depth:
            depth += {'(': 1, ')': -1}.get(text[i], 0)
            i += 1
        inner = text[m.end():i - 1]
        types.append(re.match(r'\s*([\w:]+)', inner).group(1))
        text = text[:m.start()] + inner + text[i:]

def replace(text, old, new, count=1):
    found = text.count(old)
    assert found == count or (count == 0 and found), (old, found)
    return text.replace(old, new)

def public(text):
    return re.sub(r'\bpub\((crate|super|in super::super)\)', 'pub', text)

def publish(text, names):
    for name in names:
        text, n = re.subn(rf'(?m)^(\s*)((?:const )?fn|const|struct|enum|type|mod) {name}\b', rf'\1pub \2 {name}', text)
        assert n, ('publish', name)
    return text

LEAF = lambda d: d + '/🦀️.rs'
CANONICAL = ['✍️set-cell', '➕️insert-cell', '🧽️remove-cell', '🔢️set-numeric-cells', '🔤️set-shared-string', '📥️insert-shared-string', '📤️remove-shared-string', '🧮️create-array-formula', '🧮️set-array-anchor', '🧮️replace-array-cells', '🧮️update-array-formula', '🔁️restore-shared-formula', '➕insert-sheet', '➖remove-sheet', '↕️move-sheet', '🏷️rename-sheet', '🔀️set-reference-places']
DATA = ['📋️create-table', '➖️remove-table', '↔️resize-table', '🏷️rename-table-column', '♻️restore-data-region', '🔀️reorder-rows', '🔻️set-row-filter', '🪧️rename-table', '🔁️replace-table-references', '🧮️set-calculated-column']
LINES = ['➕️insert-lines', '➖️delete-lines']
FORMATS = ['📐️set-sheet-layout', '🎨️set-cell-formats']
DRAWINGS = ['🖼️drawings', '🖼️set-sheet-drawing', '🗂️set-document-settings', '🧩️add-sheet-parts']
ANNOTATIONS = ['📌️annotations', '📌️set-annotation', '🚦️sheet-rules', '🚦️set-sheet-rules']
PLAN = ['🔁️calculation-properties']

def module(d):
    return re.sub(r'^[^a-z]+', '', d).replace('-', '_')

kinds = {}
uses = {}

def move_kinds(group, path, text):
    text, taken = cut(text, lambda head: re.match(r'(unsafe )?impl\b', head) and 'XlsxMutation' in head)
    if taken:
        kinds.setdefault(group, []).extend(taken)
        uses.setdefault(group, []).extend(l for l in text.split('\n') if l.startswith('use ') and l != 'use super::*;')
    return text

def typed_plan(text):
    text, types = unwrap(text)
    names = sorted(set(types))
    if names:
        assert len(names) == 1, names
        kind = names[0]
        kind = kind if kind == 'Self' else 'super::' + kind.removeprefix('super::')
        text = text.replace('Result<XlsxPlan, String>', f'Result<XlsxPlan<{kind}>, String>')
    return text

# canonical-edit
CANON = M + '/🧭️canonical-edit'
for name in ['🦀️.rs', 'numeric-batch.rs', 'reference-places.rs', 'dynamic-array-metadata.rs']:
    path = f'{CANON}/{name}'
    text = read(path)
    new = public(text).replace('XlsxMutation', 'CanonicalInverse')
    if name == '🦀️.rs':
        new, taken = cut(new, lambda head: re.match(r'(pub )?struct XlsxPlan\b', head) or re.match(r'(pub )?fn modified_parts\b', head))
        assert len(taken) == 2, len(taken)
        new = replace(new, 'inverse.splice(0..0, calculation.inverse);', 'inverse.splice(0..0, calculation.inverse.into_iter().map(CanonicalInverse::SetCalculationProperties));')
        new = publish(new, ['numeric_batch']) if False else new
    if new != text:
        write(path, new)

PRIVATE_FNS = re.compile(r'(?m)^(    )fn (plan|forward|restored|redo|withdrawn|edit|address_after|change)\b')

def leaf(group, d, extra=()):
    path = f'{M}/{LEAF(d)}'
    text = read(path)
    new = move_kinds(group, path, text)
    for fix in extra:
        new = fix(new)
    new = typed_plan(new)
    new = PRIVATE_FNS.sub(r'\1pub fn \2', new)
    new = public(new)
    new, _ = cut(new, lambda head: head == 'mod tests;')
    if new != text:
        write(path, new)

def anchor_transfer(text):
    text, taken = cut(text, lambda head: head.startswith('pub mod inverse_transfer'))
    assert len(taken) == 1
    body = taken[0].split('\n')[1:-1]
    body = '\n'.join(l[4:] if l.startswith('    ') else l for l in body) + '\n'
    body = replace(body, 'use super::{SetArrayAnchor,XlsxMutation,cell_address::XlsxWorksheetAddress};', 'use super::{set_array_anchor::SetArrayAnchor, XlsxMutation, cell_address::XlsxWorksheetAddress};')
    write(f'{M}/🪢️kinds/array-anchor-inverse.rs', body)
    return text

def calculation(text):
    text = replace(text, 'use super::{plan_inverse, plan_outcome, root_edits_diff, XlsxDiff, XlsxMutation, XlsxPlan, XlsxSnapshot, XmlAttr, XmlNode};', 'use super::{root_edits_diff, XlsxDiff, XlsxPlan, XlsxSnapshot, XmlAttr, XmlNode};')
    text, taken = cut(text, lambda head: re.match(r'pub fn plan_(full|array)_calculation_on_load\b', head))
    assert len(taken) == 2
    builders.extend(taken)
    text, taken = cut(text, lambda head: head.startswith('use semio_s_artifact_stdio_xlsx_base_retained_calculation'))
    uses.setdefault('sheets', []).extend(taken)
    text = publish(text, ['properties'])
    text = replace(text, 'struct CalculationProperties<\'a> {', 'pub struct CalculationProperties<\'a> {')
    text = re.sub(r'(?s)(pub struct CalculationProperties.*?\n\})', lambda m: re.sub(r'(?m)^    (\w+):', r'    pub \1:', m.group(1)), text, 1)
    return text.replace('pub(super) fn plan_full_calculation(', 'pub fn plan_full_calculation(').replace('pub(super) fn plan(', 'pub fn plan(')

builders = []
for d in CANONICAL:
    group = 'sheets' if d in ('➕insert-sheet', '➖remove-sheet', '↕️move-sheet', '🏷️rename-sheet', '🔀️set-reference-places') else 'cells'
    leaf(group, d, [anchor_transfer] if d == '🧮️set-array-anchor' else [])
for d in PLAN:
    leaf('sheets', d, [calculation])
for d in DATA:
    leaf('data', d, [lambda t: t if 'Result<XlsxPlan, String>' not in t or 'XlsxMutation::' in cut(t, lambda h: re.match(r'impl\b', h) and 'XlsxMutation' in h)[0] else t.replace('Result<XlsxPlan, String>', 'Result<XlsxPlan<super::restore_data_region::RestoreDataRegion>, String>')])
for d in LINES:
    leaf('lines', d)
for d in FORMATS:
    leaf('formats', d, [lambda t: t.replace('Result<XlsxMutation, String>', 'Result<Self, String>')])
for d in DRAWINGS[1:]:
    leaf('objects', d)
for d in ['📌️set-annotation', '🚦️set-sheet-rules']:
    leaf('objects', d)

# data region
DR = M + '/🗃️data-region'
for name in ['🦀️.rs', 'cells.rs', 'filter.rs', 'sort.rs', 'table-references.rs', 'table.rs', 'xml.rs']:
    path = f'{DR}/{name}'
    text = read(path)
    new = public(text)
    if name == '🦀️.rs':
        new = replace(new, '-> Result<Vec<XlsxMutation>, String> {', '-> Result<Vec<super::restore_data_region::RestoreDataRegion>, String> {')
        new, _ = unwrap(new)
    if new != text:
        write(path, new)

# line edit
LE = M + '/📐️line-edit'
for name in ['🦀️.rs', 'parts.rs', 'worksheet.rs', 'xml.rs']:
    path = f'{LE}/{name}'
    text = read(path)
    new = public(text)
    if name == '🦀️.rs':
        new, taken = cut(new, lambda head: head.startswith('pub fn xlsx_line_mutation'))
        builders.extend(taken)
        new, _ = cut(new, lambda head: head == 'mod tests;')
        new = replace(new, '''        let request = if stale_arrays { calculation_properties::plan_array_calculation_on_load(base)? } else { calculation_properties::plan_full_calculation_on_load(base)? };''', '''        let request = calculation_properties::plan_full_calculation(base, stale_arrays)?;''')
        new = replace(new, 'protocol::ColdMutationDiff::absorb(&mut diff, ::semio_os_kernel::ColdMutation::diff(&request, base).diff().clone());', 'protocol::ColdMutationDiff::absorb(&mut diff, request.plan(base, false)?.diff);')
        assert 'pub fn plan_lines(' in new
        new = publish(new, ['xml'])
    if new != text:
        write(path, new)

# drawings, annotations, sheet rules
for d in ['🖼️drawings']:
    for name in ['🦀️.rs', 'chart.rs']:
        path = f'{M}/{d}/{name}'
        text = read(path)
        new = public(text)
        if new != text:
            write(path, new)

path = f'{M}/📌️annotations/🦀️.rs'
text = read(path)
new, taken = cut(public(text), lambda head: head.startswith('pub fn moved('))
assert len(taken) == 1
builders.append(replace(replace(replace(taken[0], 'pub fn moved(', 'pub fn moved_annotation_mutations('), 'let found = annotations(', 'let found = annotations::annotations('), 'super::cell_address::', 'cell_address::', 2).replace('super::set_annotation::', 'set_annotation::'))
write(path, new)

path = f'{M}/🚦️sheet-rules/🦀️.rs'
text = read(path)
new, taken = cut(public(text), lambda head: head.startswith('pub fn transfer_mutations') or head.startswith('pub fn replace('))
assert len(taken) == 2
for item in taken:
    item = item.replace('pub fn transfer_mutations(', 'pub fn sheet_rule_transfer_mutations(').replace('pub fn replace(', 'pub fn sheet_rules_mutation(')
    item = item.replace('out.push(replace(', 'out.push(sheet_rules_mutation(').replace('super::set_sheet_rules::', 'set_sheet_rules::')
    builders.append(item)
new, _ = cut(new, lambda head: head == 'mod tests;') if False else (new, [])
write(path, new)

# recalculation
path = f'{M}/🧮️recalculation/🦀️.rs'
text = read(path)
new = replace(text, 'pub use super::canonical_edit::{ArrayAnchorPlacement, ArrayCreationPreview};\n', '')
new = replace(new, 'super::calculation_properties::plan_array_calculation_on_load(&next) } else { super::calculation_properties::plan_full_calculation_on_load(&next) };', 'plan_array_calculation_on_load(&next) } else { plan_full_calculation_on_load(&next) };')
new = replace(new, 'let structural_inverse = plan.inverse;', 'let structural_inverse: Vec<XlsxMutation> = plan.inverse.into_iter().map(Into::into).collect();')
new = replace(new, 'Result<XlsxPlan, String> {', 'Result<XlsxPlan<XlsxMutation>, String> {')
write(path, new)

import json
json.dump({'kinds': kinds, 'uses': {k: sorted(set(v)) for k, v in uses.items()}, 'builders': builders}, open(S + '/tools/collected.json', 'w'), ensure_ascii=False, indent=1)

# aggregate leaf that stays and builds its own inverse
path = f'{M}/➕️insert-cells/🦀️.rs'
write(path, replace(read(path), 'Result<XlsxPlan, String>', 'Result<XlsxPlan<XlsxMutation>, String>'))

K = M + '/🪢️kinds'
HEADS = {
    'cells': '//! 🧮️ Mutation kinds of cells, shared strings and array formulas.\n\nuse super::*;\n' + uses['cells'][0] + '\n' if False else None,
}
MOVED_FOLDERS = CANONICAL + PLAN + DATA + LINES + FORMATS + DRAWINGS + ANNOTATIONS
DECLARED = {}
for d in MOVED_FOLDERS:
    for name in re.findall(r'(?m)^(?:pub(?:\([^)]*\))? )?(?:struct|enum) (\w+)', read(f'{M}/{d}/🦀️.rs')):
        DECLARED.setdefault(name, []).append(module(d))

def unqualified_types(body):
    stripped = re.sub(r'"(\\.|[^"\\])*"', '""', re.sub(r'(?m)//.*$', '', body))
    found = []
    for name, modules in sorted(DECLARED.items()):
        if re.search(rf'(?<![\w:.]){name}\b(?!\s*:(?!:))', stripped):
            assert len(modules) == 1, (name, modules)
            found.append(f'use super::{modules[0]}::{name};')
    return found

def kind_file(group, doc, extra=()):
    body = '\n\n'.join(kinds[group])
    extra = list(extra) + unqualified_types(body)
    write(f'{K}/{group}.rs', f'//! {doc}\n\nuse super::*;\n' + ''.join(e + '\n' for e in extra) + '\n' + body + '\n')

kind_file('cells', '🔢️ Mutation kinds of cells, shared strings and array formulas.', [l for l in uses['cells'] if 'retained' in l])
kind_file('sheets', '📑️ Mutation kinds of sheets, reference places and calculation properties.', [l for l in uses['sheets'] if 'retained_calculation' in l and '\n' in l or l.startswith('use semio_s_artifact_stdio_xlsx_base_retained_calculation::{\n')][:1])
kind_file('data', '🗃️ Mutation kinds of data regions and tables.')
kind_file('lines', '📐️ Mutation kinds of row and column edits.')
kind_file('formats', '🎨️ Mutation kinds of sheet layout and cell formats.')
kind_file('objects', '🖼️ Mutation kinds of drawings, annotations, rules and settings.')

def builder(name):
    found = [b for b in builders if re.search(rf'pub fn {name}\b', b)]
    assert len(found) == 1, name
    return found[0]
order = ['plan_full_calculation_on_load', 'plan_array_calculation_on_load', 'xlsx_line_mutation', 'moved_annotation_mutations', 'sheet_rule_transfer_mutations', 'sheet_rules_mutation']
write(f'{K}/builders.rs', '''//! 🧰️ Gestures spelled as mutations of this vocabulary.

use super::*;
use super::calculation_properties::plan_full_calculation;
use super::cell_address::{xlsx_worksheet_address, xlsx_worksheet_part_path};
use super::line_edit::{plan_lines, LineEdit, LineRefusal};
use super::sheet_rules::{areas, ranged, renumbered, subtract, RuleTransfer, SheetRules};
use xlsx_model::shared_formula::reference_transform::Area;

''' + '\n\n'.join(builder(n) for n in order) + '\n')

VARIANT_MODULE = {'SetCalculationProperties': 'calculation_properties', 'SetCell': 'set_cell', 'InsertCell': 'insert_cell', 'RemoveCell': 'remove_cell', 'SetNumericCells': 'set_numeric_cells', 'SetSharedString': 'set_shared_string', 'InsertSharedString': 'insert_shared_string', 'RemoveSharedString': 'remove_shared_string', 'SetArrayAnchor': 'set_array_anchor', 'ReplaceArrayCells': 'replace_array_cells', 'UpdateArrayFormula': 'update_array_formula', 'RestoreSharedFormula': 'restore_shared_formula', 'InsertSheet': 'insert_sheet', 'RemoveSheet': 'remove_sheet', 'MoveSheet': 'move_sheet', 'RenameSheet': 'rename_sheet', 'SetReferencePlaces': 'set_reference_places'}
CANONICAL_ORDER = ['SetCell', 'InsertCell', 'RemoveCell', 'SetNumericCells', 'SetSharedString', 'InsertSharedString', 'RemoveSharedString', 'SetArrayAnchor', 'ReplaceArrayCells', 'UpdateArrayFormula', 'RestoreSharedFormula', 'InsertSheet', 'RemoveSheet', 'MoveSheet', 'RenameSheet', 'SetReferencePlaces', 'SetCalculationProperties']

conversions = ['//! 🔀️ Lifts the inverses of canonical edits into the vocabulary; single leaves lift through the derived conversions.\n\nuse super::*;\n']
arms = '\n'.join(f'            CanonicalInverse::{v}(leaf) => Self::{v}(leaf),' for v in CANONICAL_ORDER)
conversions.append(f'impl From<CanonicalInverse> for XlsxMutation {{\n    fn from(inverse: CanonicalInverse) -> Self {{\n        match inverse {{\n{arms}\n        }}\n    }}\n}}\n')
write(f'{K}/conversions.rs', '\n'.join(conversions))

def crate(name):
    return 'semio_s_artifact_stdio_xlsx_base_' + name
PUBLIC = {
    'mutation_plan': ['calculation_properties'],
    'canonical_edit': ['canonical_edit'] + [module(d) for d in CANONICAL],
    'data_region': ['data_region'] + [module(d) for d in DATA],
    'line_edit': ['line_edit'] + [module(d) for d in LINES],
    'cell_formats': [module(d) for d in FORMATS],
    'drawings': [module(d) for d in DRAWINGS],
    'sheet_annotations': [module(d) for d in ANNOTATIONS],
}
OWNER = {m: c for c, ms in PUBLIC.items() for m in ms}
json.dump(OWNER, open(S + '/tools/owners.json', 'w'), indent=1)

# aggregate root
path = f'{M}/🦀️.rs'
text = read(path)
moved = set(OWNER)
for name in sorted(moved):
    text, n = re.subn(rf'(?m)^#\[path = "[^"]+"\]\n(pub )?mod {name};\n', '', text)
    assert n == 1, name
imports = ''.join(f'use {crate(c)}::{{{", ".join(ms)}}};\n' if len(ms) > 1 else f'use {crate(c)}::{ms[0]};\n' for c, ms in PUBLIC.items())
imports += f'use {crate("canonical_edit")}::CanonicalInverse;\nuse {crate("mutation_plan")}::{{root_edits_diff, XlsxPlan}};\n'
mounts = '''#[path = "🪢️kinds/builders.rs"]
mod builders;
pub use builders::{moved_annotation_mutations, plan_array_calculation_on_load, plan_full_calculation_on_load, sheet_rule_transfer_mutations, sheet_rules_mutation, xlsx_line_mutation};
#[path = "🪢️kinds/conversions.rs"]
mod conversions;
#[path = "🪢️kinds/array-anchor-inverse.rs"]
pub mod array_anchor_inverse;
'''
mounts += ''.join(f'#[path = "🪢️kinds/{g}.rs"]\nmod {g}_kinds;\n' for g in ['cells', 'sheets', 'data', 'lines', 'formats', 'objects'])
text = replace(text, '//#region 🔖️Mutations\n', '//#region 🔖️Mutations\n' + imports + mounts)
text = replace(text, 'use canonical_edit::XlsxPlan;\n', '')
a = text.index('/// 🧾️ The outcome of a prepared plan')
b = text.index('pub use semio_s_artifact_stdio_xlsx_base_opc_diff::{insert_xml_part_diff')
text = text[:a] + '''/// 🧾️ The outcome of a prepared plan: its compact diff, or the refusal naming why it cannot be built.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(crate) fn plan_outcome<I>(plan: Result<XlsxPlan<I>, String>) -> protocol::MutationOutcome<XlsxDiff> {
    match plan {
        Ok(plan) => protocol::MutationOutcome::new(plan.diff),
        Err(message) => protocol::MutationOutcome::error("mutation.target-mismatch", message, ["xmlParts"]),
    }
}

/// ↩️ The concrete inverse of a prepared plan; a refused plan has nothing to undo.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(crate) fn plan_inverse<I: Into<XlsxMutation>>(plan: Result<XlsxPlan<I>, String>) -> Vec<XlsxMutation> {
    plan.map(|plan| plan.inverse.into_iter().map(Into::into).collect()).unwrap_or_default()
}
''' + text[b:]
a = text.index('/// 🧾️ The diff that applies one XML `root` edit')
b = text.index('//#endregion 🔖️MutationTrait')
text = text[:a] + text[b:]
laws = ''
for name, leaf_name, directory in [('calculation_properties_laws', 'calculation_properties', '🔁️calculation-properties'), ('sheet_layout_laws', 'set_sheet_layout', '📐️set-sheet-layout'), ('cell_format_laws', 'set_cell_formats', '🎨️set-cell-formats'), ('line_edit_laws', 'line_edit', '📐️line-edit')]:
    extra = '    use super::line_edit::xml::{children, read, tag, text};\n    use xlsx_model::inferences::workbook::project_defined_names;\n' if leaf_name == 'line_edit' else ''
    laws += f'#[cfg(test)]\n#[path = "."]\nmod {name} {{\n    use super::{leaf_name}::*;\n    use super::*;\n{extra}    #[path = "{directory}/🧪️tests/🦀️.rs"]\n    mod tests;\n}}\n'
text = replace(text, '//#region 🧪️Tests\n', '//#region 🧪️Tests\n' + laws)
write(path, text)

# crates
for item in ['entries', 'source']:
    pass
p = f'{S}/tree/{M}/🚦️sheet-rules/🦀️.rs'
t = publish(open(p, encoding='utf-8').read(), ['entries', 'source'])
open(p, 'w', encoding='utf-8').write(t)

canon_original = read(f'{M}/🧭️canonical-edit/🦀️.rs')
start = canon_original.index('/// 🧩️ The diff that applies one XML diff to each named part.')
end = canon_original.index('\n}\n', start) + 3
modified = canon_original[start:end].replace('pub(super) fn', 'pub fn')
root_text = read(f'{M}/🦀️.rs')
a = root_text.index('/// 🧾️ The diff that applies one XML `root` edit')
b = root_text.index('//#endregion 🔖️MutationTrait')
root_edits = root_text[a:b].rstrip().replace('canonical_edit::modified_parts', 'modified_parts').replace('semio_s_artifact_stdio_xml::schema::diff::XmlNodeDiff', 'XmlNodeDiff').replace('semio_s_artifact_stdio_xml::schema::diff::XmlDiff', 'XmlDiff')

EXTERN = 'extern crate semio_os_kernel as dsl;\nextern crate semio_os_kernel as protocol;\nextern crate semio_framework_value_derive as value_derive;\n'
MODEL = 'use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema as xlsx_model;\n'
INFER = 'use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences as xlsx_inferences;\n'
OPC = 'semio_s_artifact_stdio_xlsx_base_opc_diff'
XMLSNAP = 'use semio_s_artifact_stdio_xml::schema::snapshot::{XmlAttr, XmlNode};\n'

def mount(path, name, visibility='pub '):
    return f'#[path = "{path}"]\n{visibility}mod {name};\n'

write(f'{M}/🧾️plan/🦀️.rs', '//! 🧾️ The plan a mutation leaf builds: its sparse diff and the leaves that undo it.\n\n' + EXTERN + '\n' + MODEL
    + 'use xlsx_model::diff::{XlsxDiff, XlsxXmlPartDiff, XlsxXmlPartModification, XlsxXmlPartsDelta};\nuse xlsx_model::snapshot::XlsxSnapshot;\n'
    + 'use semio_s_artifact_stdio_xml::schema::diff::{XmlDiff, XmlNodeDiff};\n' + XMLSNAP + '\n'
    + mount('../🔁️calculation-properties/🦀️.rs', 'calculation_properties') + '\n'
    + '/// 🧩️ The sparse diff one leaf produces, with the concrete leaves that undo it.\npub struct XlsxPlan<I> {\n    pub diff: XlsxDiff,\n    pub inverse: Vec<I>,\n}\n\n'
    + modified + '\n' + root_edits + '\n')

BASE_USE = 'use xlsx_model::{diff::XlsxDiff, snapshot::XlsxSnapshot};\n'

def lib(folder, doc, body):
    write(f'{M}/{folder}/📦️packages/🦀️rust/🦀️.rs', f'//! {doc}\n\n' + EXTERN + '\n' + body)

def leaves(names):
    return ''.join(mount(f'../../../{d}/🦀️.rs', module(d)) for d in names)

PLAN_USE = 'use semio_s_artifact_stdio_xlsx_base_mutation_plan::XlsxPlan;\n'
lib('🧭️canonical-edit', '🧭️ Canonical SpreadsheetML cell, sheet and shared string edits with the leaves that carry them.',
    MODEL + INFER + 'use xlsx_model::{diff::XlsxDiff, snapshot::{XlsxCellValue, XlsxSheet, XlsxSnapshot}};\n' + XMLSNAP
    + 'use xlsx_inferences::cell_address;\nuse semio_s_artifact_stdio_xlsx_base_mutation_plan::{calculation_properties, modified_parts};\n\n'
    + mount('../../🦀️.rs', 'canonical_edit') + leaves(CANONICAL) + '\n'
    + '/// ↩️ A leaf that undoes a canonical edit.\npub enum CanonicalInverse {\n' + ''.join(f'    {v}({VARIANT_MODULE[v]}::{v}),\n' for v in CANONICAL_ORDER) + '}\n\n'
    + '/// 🧩️ A canonical edit\'s plan.\npub type XlsxPlan = semio_s_artifact_stdio_xlsx_base_mutation_plan::XlsxPlan<CanonicalInverse>;\n')

lib('🗃️data-region', '🗃️ Tables, filters and row order, with the leaves that carry them.',
    MODEL + INFER + BASE_USE + 'use xlsx_model::snapshot::XlsxCellValue;\nuse semio_s_artifact_stdio_xlsx_base_canonical_edit::canonical_edit;\n' + XMLSNAP + 'use xlsx_inferences::cell_address;\n' + f'use {OPC} as opc_layer;\nuse {OPC}::insert_xml_part_diff;\nuse semio_s_artifact_stdio_xlsx_base_mutation_plan::{{root_edits_diff, XlsxPlan}};\n' + '\n'
    + mount('../../🦀️.rs', 'data_region') + leaves(DATA))
lib('📐️line-edit', '📐️ Row and column insertion and deletion with their leaves.',
    MODEL + INFER + BASE_USE + 'use xlsx_model::snapshot::XlsxCellValue;\n' + XMLSNAP + 'use xlsx_inferences::cell_address;\n' + f'use {OPC} as opc_layer;\n'
    + f'use {OPC}::{{insert_xml_part_diff, remove_xml_part_diff}};\nuse semio_s_artifact_stdio_xlsx_base_mutation_plan::{{calculation_properties, root_edits_diff, XlsxPlan}};\n\n'
    + mount('../../🦀️.rs', 'line_edit') + leaves(LINES))
lib('🎨️set-cell-formats', '🎨️ Sheet layout and cell formats with their leaves.',
    MODEL + INFER + BASE_USE + 'use xlsx_model::snapshot::XlsxCellValue;\n' + XMLSNAP + 'use xlsx_inferences::cell_address;\n' + PLAN_USE + '\n'
    + leaves(FORMATS))
lib('🖼️drawings', '🖼️ Drawing objects, document settings and duplicated sheet parts with their leaves.',
    MODEL + INFER + BASE_USE + XMLSNAP + 'use xlsx_inferences::cell_address;\nuse semio_s_artifact_stdio_xlsx_base_data_region::data_region;\n' + PLAN_USE + '\n'
    + mount('../../🦀️.rs', 'drawings') + leaves(DRAWINGS[1:]))
lib('🚦️sheet-rules', '🚦️ Notes, links, conditional formats and data validations with their leaves.',
    MODEL + INFER + BASE_USE + 'use xlsx_model::snapshot::XlsxCellValue;\n' + XMLSNAP + 'use xlsx_inferences::cell_address;\nuse semio_s_artifact_stdio_xlsx_base_data_region::data_region;\nuse semio_s_artifact_stdio_xlsx_base_cell_formats::set_cell_formats;\nuse semio_s_artifact_stdio_xlsx_base_mutation_plan::{root_edits_diff, XlsxPlan};\n' + '\n'
    + mount('../../🦀️.rs', 'sheet_rules') + leaves([d for d in ANNOTATIONS if d != '🚦️sheet-rules']))

# formula crate
F = V + '/🧮️formula'
VOCAB = 'semio_s_artifact_stdio_xlsx_base_vocabulary'
text = read(f'{V}/🦀️.rs')
new, n = re.subn(r'(?m)^(///[^\n]*\n)?#\[path = "🧮️formula/🦀️\.rs"\]\npub mod formula;\n', '', text)
assert n == 1
write(f'{V}/🦀️.rs', new)
write(f'{F}/🦀️.rs', replace(read(f'{F}/🦀️.rs'), 'use super::{column_index, XLSX_MAX_COLUMN, XLSX_MAX_ROW};', f'use {VOCAB}::{{column_index, XLSX_MAX_COLUMN, XLSX_MAX_ROW}};'))
write(f'{F}/🗂️structured/🦀️.rs', replace(read(f'{F}/🗂️structured/🦀️.rs'), 'use super::super::column_letter;', f'use {VOCAB}::column_letter;'))
write(f'{F}/📦️packages/🦀️rust/Cargo.toml', f'''[package]
workspace = "{os.path.relpath('/' + X, f'/{F}/📦️packages/🦀️rust')}"
name = "semio-s-artifact-stdio-xlsx-base-formula"
version.workspace = true
edition.workspace = true
rust-version.workspace = true
description = "🧮️ SpreadsheetML formula syntax, structured references and storage spelling."

[package.metadata.semio]
role = "artifact"

[lints]
workspace = true

[lib]
path = "../../🦀️.rs"

[dependencies]
semio-s-artifact-stdio-xlsx-base-vocabulary = {{ path = "{os.path.relpath('/' + V + '/📦️packages/🦀️rust', f'/{F}/📦️packages/🦀️rust')}" }}

[dev-dependencies]
serde_json = {{ workspace = true }}
''')

# table headers: the pure reading half belongs to the data region
TH = f'{M}/🧮️recalculation/table-headers.rs'
text = read(TH)
head = text[:text.index('use super::*;')]
use_area = 'use xlsx_model::shared_formula::reference_transform::{parse_area, Area};\n'
rest = text[text.index(use_area) + len(use_area):]
split = rest.index('/// 🏷️ The mutations that bring table column names')
pure, mutations = rest[:split], rest[split:]
pure = pure.replace('pub(super) ', 'pub ')
pure = publish(pure, ['Table', 'attribute', 'tables', 'header_text', 'rename_column', 'renamed_columns'])
pure = re.sub(r'(?s)(pub struct Table<.*?\n\})', lambda m: re.sub(r'(?m)^    (\w+):', r'    pub \1:', m.group(1)), pure, 1)
write(f'{M}/🗃️data-region/headers.rs', head + 'use super::*;\n' + use_area + '\n' + pure.rstrip() + '\n')
write(TH, head + 'use super::*;\nuse super::super::data_region::headers::{attribute, header_text, rename_column, renamed_columns, tables};\n' + use_area + '\n' + mutations)

def patch(path, old, new, count=1):
    p = f'{S}/tree/{path}'
    t = open(p, encoding='utf-8').read()
    open(p, 'w', encoding='utf-8').write(replace(t, old, new, count))

patch(f'{M}/🗃️data-region/🦀️.rs', '#[path = "xml.rs"]', '#[path = "headers.rs"]\npub mod headers;\n#[path = "xml.rs"]')
patch(f'{M}/🧮️recalculation/🦀️.rs', 'pub use table_headers::xlsx_breaks_table_header;\n', 'use super::data_region::headers::has_tables;\n')
t = open(f'{S}/tree/{M}/🧮️recalculation/🦀️.rs', encoding='utf-8').read()
open(f'{S}/tree/{M}/🧮️recalculation/🦀️.rs', 'w', encoding='utf-8').write(t.replace('table_headers::has_tables(', 'has_tables('))

# manifests
AGG = f'{M}/📦️packages/🦀️rust'
agg_manifest = read(f'{AGG}/Cargo.toml')
def section(text, name):
    start = text.index(f'[{name}]\n') + len(name) + 3
    end = text.find('\n[', start)
    return text[start:end if end >= 0 else len(text)]
DEPENDENCIES = {}
for line in (section(agg_manifest, 'dependencies') + '\n' + section(agg_manifest, 'dev-dependencies')).split('\n'):
    m = re.match(r'([\w-]+) = \{(.*)\}', line)
    if m:
        DEPENDENCIES.setdefault(m.group(1).replace('-', '_'), (m.group(1), m.group(2)))
CRATES = {'mutation_plan': '🧾️plan', 'canonical_edit': '🧭️canonical-edit', 'data_region': '🗃️data-region', 'line_edit': '📐️line-edit', 'cell_formats': '🎨️set-cell-formats', 'drawings': '🖼️drawings', 'sheet_annotations': '🚦️sheet-rules'}
DESCRIPTIONS = {'mutation_plan': '🧾️ The plan a mutation leaf builds, and the calculation properties leaf every edit layer requests.', 'canonical_edit': '🧭️ Canonical SpreadsheetML cell, sheet and shared string edits and their leaves.', 'data_region': '🗃️ Tables, filters, row order and their leaves.', 'line_edit': '📐️ Row and column insertion and deletion and their leaves.', 'cell_formats': '🎨️ Sheet layout, cell formats and their leaves.', 'drawings': '🖼️ Drawing objects, document settings, sheet parts and their leaves.', 'sheet_annotations': '🚦️ Notes, links, sheet rules and their leaves.'}
for c, folder in CRATES.items():
    name = crate(c)
    DEPENDENCIES[name] = (name.replace('_', '-'), ' path = ' + json.dumps(os.path.relpath(f'/{M}/{folder}/📦️packages/🦀️rust', f'/{AGG}'), ensure_ascii=False) + ' ')

def source(files):
    out = ''
    for rel in files:
        p = f'{S}/tree/{M}/{rel}'
        out += open(p if os.path.exists(p) else effective(f'{M}/{rel}'), encoding='utf-8').read() + '\n'
    return re.sub(r'(?m)^\s*//.*$', '', out)

def referenced(text):
    names = set(re.findall(r'\bsemio_[a-z0-9_]+', text))
    if re.search(r'\b(dsl|protocol|store)::', text):
        names.add('semio_os_kernel')
    if re.search(r'\bvalue_derive::', text):
        names.add('semio_framework_value_derive')
    return names

def requirement(name, package):
    key, body = DEPENDENCIES[name]
    def rebase(m):
        absolute = os.path.normpath(os.path.join('/', AGG, m.group(1)))
        return 'path = ' + json.dumps(os.path.relpath(absolute, '/' + package), ensure_ascii=False)
    body = re.sub(r'path = "([^"]+)"', rebase, body)
    return key + ' = {' + body + '}'

def folder_files(folders, tests=False):
    out = []
    for folder in folders:
        for d, _, fs in os.walk(effective(f'{M}/{folder}') if False else f'{S}/eff/{folder}'):
            for f in fs:
                rel = os.path.relpath(os.path.join(d, f), f'{S}/eff')
                if f.endswith('.rs') and '📦️packages' not in rel and ('🧪️tests' in rel) == tests:
                    out.append(rel)
    return out

FOLDERS = {'mutation_plan': ['🔁️calculation-properties'], 'canonical_edit': ['🧭️canonical-edit'] + CANONICAL, 'data_region': ['🗃️data-region'] + DATA, 'line_edit': ['📐️line-edit'] + LINES, 'cell_formats': FORMATS, 'drawings': DRAWINGS, 'sheet_annotations': ANNOTATIONS}
TESTED = {'data_region': ['🗃️data-region'], 'sheet_annotations': ['🚦️sheet-rules']}
for c, folder in CRATES.items():
    package = f'{M}/{folder}/📦️packages/🦀️rust'
    extra = [f'{folder}/📦️packages/🦀️rust/🦀️.rs'] if c != 'mutation_plan' else [f'{folder}/🦀️.rs']
    body = source(folder_files(FOLDERS[c]) + extra + (['🗃️data-region/headers.rs'] if c == 'data_region' else []))
    used = referenced(body) - {crate(c)}
    used |= {'semio_framework_value', 'semio_framework_value_derive', 'semio_os_kernel'} | ({'semio_framework_pack_json'} if 'canonical_json' in body else set())
    tests = source(folder_files(TESTED.get(c, []), True)) if c in TESTED else ''
    dev = referenced(tests) - used - {crate(c)}
    if 'serde_json' in tests:
        dev.add('serde_json')
    unknown = (used | dev) - set(DEPENDENCIES) - {'serde_json'}
    assert not unknown, (c, unknown)
    lib_path = '../../🦀️.rs' if c == 'mutation_plan' else '🦀️.rs'
    manifest = f'''[package]
workspace = "{os.path.relpath('/' + X, '/' + package)}"
name = "{crate(c).replace('_', '-')}"
version.workspace = true
edition.workspace = true
rust-version.workspace = true
description = "{DESCRIPTIONS[c]}"

[package.metadata.semio]
role = "artifact"

[lints]
workspace = true

[lib]
path = "{lib_path}"

[dependencies]
''' + ''.join(requirement(n, package) + '\n' for n in sorted(used))
    if dev:
        manifest += '\n[dev-dependencies]\n' + ''.join(('serde_json = { workspace = true }' if n == 'serde_json' else requirement(n, package)) + '\n' for n in sorted(dev))
    write(f'{package}/Cargo.toml', manifest)

added = ''.join(requirement(crate(c), AGG) + '\n' for c in CRATES)
new_manifest = replace(agg_manifest, '[dependencies]\n', '[dependencies]\n' + added)
aggregate_files = ['🦀️.rs', '📦️packages/🦀️rust/🦀️.rs'] + [f'🪢️kinds/{f}' for f in os.listdir(f'{S}/tree/{M}/🪢️kinds')]
moved_dirs = {d for ds in FOLDERS.values() for d in ds}
io = f'{S}/eff/'
for d, _, fs in os.walk(f'{S}/eff'):
    for f in fs:
        rel = os.path.relpath(os.path.join(d, f), f'{S}/eff')
        top = rel.split('/')[0]
        if f.endswith('.rs') and top not in moved_dirs and '📦️' not in rel and not top.startswith(('↩️', '🧳️', '🛡️', '🔗')):
            aggregate_files.append(rel)
body = source(sorted(set(aggregate_files)))
for io_file in [f'{B}/🚪️io/💾️binary/🧬️mutations/🦀️.rs', f'{B}/🚪️io/📝️text/🧬️mutations/🦀️.rs']:
    body += read(io_file)
unused = [n for n in referenced(section(agg_manifest, 'dependencies').replace('-', '_')) if n in DEPENDENCIES and n not in referenced(body)]
print('aggregate dependencies without a reference:', unused)
for name in ['semio-s-artifact-stdio-xlsx-base-number-format', 'semio-s-artifact-stdio-xlsx-base-retained-remove']:
    new_manifest, n = re.subn(rf'(?m)^{name} = .*\n', '', new_manifest)
    assert n == 1, name
write(f'{AGG}/Cargo.toml', new_manifest)

# array anchor crate
AA = V + '/🧮️array-anchor'
AA_FILES = ['lexemes', 'backing', 'funding', 'input']
text = open(f'{S}/tree/{V}/🦀️.rs', encoding='utf-8').read()
start = text.index('#[path = "🧮️array-anchor/🦀️.rs"]')
end = text.index('pub mod array_anchor_input;\n') + len('pub mod array_anchor_input;\n')
declarations = text[start:end]
text = text[:start].rstrip() + '\n' + text[end:]
text = publish(text, ['column_letter_in'])
open(f'{S}/tree/{V}/🦀️.rs', 'w', encoding='utf-8').write(text)
lexemes = f'{V}/array-anchor-lexemes.rs'
write(lexemes, replace(read(lexemes), 'qualified_names::WorksheetQualifiedNameCursor}', 'WorksheetQualifiedNameCursor}'))
mounts = '#[path = "../../🦀️.rs"]\npub mod array_anchor;\n' + ''.join(f'#[path = "../../../array-anchor-{n}.rs"]\npub mod array_anchor_{n};\n' for n in AA_FILES)
write(f'{AA}/📦️packages/🦀️rust/🦀️.rs', '//! 🧮️ Funded construction of array anchor cells from borrowed lexemes.\n\nuse semio_s_artifact_stdio_xlsx_base_vocabulary::{column_letter_in, WorksheetQualifiedNameCursor, XLSX_MAX_COLUMN, XLSX_MAX_ROW};\n\n' + mounts)
package = f'{AA}/📦️packages/🦀️rust'
aa_deps = [requirement('semio_framework_value', package), requirement('semio_s_artifact_stdio_xml', package), f'semio-s-artifact-stdio-xlsx-base-vocabulary = {{ path = "{os.path.relpath("/" + V + "/📦️packages/🦀️rust", "/" + package)}" }}']
write(f'{package}/Cargo.toml', f'''[package]
workspace = "{os.path.relpath('/' + X, '/' + package)}"
name = "semio-s-artifact-stdio-xlsx-base-array-anchor"
version.workspace = true
edition.workspace = true
rust-version.workspace = true
description = "🧮️ Funded construction of SpreadsheetML array anchor cells."

[package.metadata.semio]
role = "artifact"

[lints]
workspace = true

[lib]
path = "🦀️.rs"

[dependencies]
''' + ''.join(d + '\n' for d in aa_deps))
