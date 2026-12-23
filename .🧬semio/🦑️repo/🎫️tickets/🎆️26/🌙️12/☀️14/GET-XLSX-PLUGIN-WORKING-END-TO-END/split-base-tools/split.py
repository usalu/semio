"""Splits semio-s-artifact-stdio-xlsx-base. Reads the effective source (integration-7 over live), writes ../tree and ../base.
Rerunnable: every output is derived from the sources. Usage: python3 -I split.py"""
import sys, os, re, json, shutil, collections
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from rust import *

Z='/private/tmp/claude-501/s/738254330466/scratchpad'
ROOT='/Users/ueli/Documents/semio'
I=os.environ.get('SPLIT_I',Z+'/integration-7/tree')
OUT=os.environ.get('SPLIT_OUT',Z+'/split-base')
X='✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx'
SUB=X+'/🏅️standards/🔖️ecma-376/🪆️subsets'
B=SUB+'/🧱️base'
E=B+'/✏️editor'
FW='🧰️framework'

def src(p): return I+'/'+p if os.path.exists(I+'/'+p) else ROOT+'/'+p
def exists(p): return os.path.exists(src(p))
def read(p): return open(src(p),encoding='utf-8',newline='').read()
ORIGINAL={}; NEW={}
def get(p):
    if p not in NEW:
        ORIGINAL[p]=read(p); NEW[p]=ORIGINAL[p].replace('\r\n','\n')
    return NEW[p]

P='semio_s_artifact_stdio_xlsx_base'
BASEPATH=('editor','xlsx','standards','v_ecma_376','subsets','base')
IO=('semio_s_artifact_stdio_xlsx_base_io','standards','v_ecma_376','subsets','base','io')
PIN=('semio_s_artifact_stdio_xlsx_worksheet_pin',)
COMMANDS=('semio_s_artifact_stdio_xlsx_base_commands',)

# key: (suffix, package parent folder below E, lib file below E, description)
CRATES={
 'D':('cell-value','🔡️cell-value','🔡️cell-value/🦀️.rs','🔡️ Spelling, parsing, look and formula text of one XLSX cell value and the cell addresses of a grid.'),
 'N':('cell-entry','📝️cell-entry','📝️cell-entry/🦀️.rs','📝️ What one XLSX cell accepts and stores: data regions, table formulas, protection, validation and formats.'),
 'M':('cell-edit','✒️cell-edit','✒️cell-edit/🦀️.rs','✒️ The mutations of one typed, exact or array cell entry.'),
 'CB':('clipboard','📋️clipboard','📋️clipboard/🦀️.rs','📋️ Copy, cut, paste and clear of XLSX cell ranges.'),
 'FL':('fill','🖌️fill','🖌️fill/🦀️.rs','🖌️ Filling and series of XLSX cell ranges.'),
 'DL':('delimited','📑️delimited','📑️delimited/🦀️.rs','📑️ Delimited text import and export of XLSX worksheets.'),
 'W':('grid-window','🪟️grid-window','🪟️grid-window/🦀️.rs','🪟️ The window state of one XLSX grid: panel sessions, sheet index and selection summary.'),
 'DP':('data-panels','🗃️data/🎛️panels','🗃️data/🎛️panels/🦀️.rs','🎛️ Sort, filter, table, find and replace panels and jobs of the XLSX grid.'),
 'AN':('annotations','📌️annotate','📌️annotate/🦀️.rs','📌️ Notes, links and the sheet view of an XLSX worksheet.'),
 'RU':('rules','🚦️rules','🚦️rules/🦀️.rs','🚦️ Conditional formatting and data validation rules of XLSX worksheets.'),
 'DR':('drawing-panels','🖼️drawings','🖼️drawings/🦀️.rs','🖼️ Pictures and charts of XLSX worksheets.'),
 'SS':('sheets','🗂️sheets','🗂️sheets/🦀️.rs','🗂️ Sheet visibility, colour, protection, defined names and duplication of XLSX workbooks.'),
 'PR':('print','🖨️print','🖨️print/🦀️.rs','🖨️ Page setup, layout, preview and PDF export of XLSX worksheets.'),
 'SP':('sheet-panels','🗂️sheets/🎛️panels','🗂️sheets/🎛️panels/🦀️.rs','🗂️ Sheet, row, column and print commands, dialogs and retained jobs of the XLSX editor.'),
}
def cname(k): return (P+'_'+CRATES[k][0].replace('-','_'),)

# old module path -> (crate, new path)
MODULES={
 ('formula_entry',):('D',('formula_entry',)), ('cell_appearance',):('D',('cell_appearance',)),
 ('table_formulas',):('N',('table_formulas',)), ('cell_rules',):('N',('cell_rules',)), ('typed_entry',):('N',('typed_entry',)),
 ('written',):('N',('written',)), ('cell_format',):('N',('cell_format',)), ('data',):('N',('data',)),
 ('data','job'):('DP',('data','job')), ('data','view'):('DP',('data','view')), ('data','session'):('W',('data_session',)),
 ('find',):('W',('find',)), ('find','job'):('DP',('find','job')), ('find','view'):('DP',('find','view')),
 ('grid_window',):('W',()), ('clipboard',):('CB',()), ('fill',):('FL',()), ('delimited',):('DL',()),
 ('annotate',):('AN',()), ('sheet_view',):('AN',('sheet_view',)), ('rules',):('RU',()), ('drawings',):('DR',()),
 ('sheets',):('SS',()), ('sheets','job'):('SP',('job',)), ('sheets','surface'):('SP',('surface',)), ('print',):('PR',()),
 ('automatic_spill',):('M',('automatic_spill',)), ('array_anchor_work',):('M',('array_anchor_work',)),
 ('array_command_job',):('M',('array_command_job',)), ('array_creation_work',):('M',('array_creation_work',)),
 ('array_creation_publication',):('M',('array_creation_publication',)),
 ('cell_value',):('D',()), ('selection',):('D',('selection',)), ('edit_vocabulary',):('D',('edit_vocabulary',)),
 ('cell_edit',):('M',()),
 ('sheet_index',):('W',('sheet_index',)), ('selection_summary',):('W',('selection_summary',)),
 ('workbook_commands',):('SP',('workbook_commands',)), ('line_commands',):('SP',('line_commands',)),
 ('note_session',):('W',('note_session',)), ('rules_session',):('W',('rules_session',)),
 ('drawing_session',):('W',('drawing_session',)), ('preview_session',):('W',('preview_session',)),
}
# modules that stay in the root crate
ROOT_MODULES={'modes','edit_rules','draft_reference','activity','window_target','presence','config'}

VALUE_ITEMS=['xlsx_decimal_separator','format_xlsx_number','parse_xlsx_number','spell_xlsx_text','render_xlsx_cell_value','parse_xlsx_cell_value','parse_xlsx_boolean','xlsx_canonical_cell_text','xlsx_cell_revision','xlsx_array_groups_in_part','xlsx_array_range','xlsx_array_fault','xlsx_partial_array_fault','XlsxHostContext','xlsx_missing_clock_effect','xlsx_recalculation_emit','xlsx_structural_emit','xlsx_circular_reference_effects']
EDIT_ITEMS=['xlsx_array_create_fields','xlsx_array_create_finish','xlsx_array_create_finish_in','xlsx_set_cell_emit_fields','xlsx_set_cell_emit_fields_in','xlsx_set_cell_plan','xlsx_prepare_edited_worksheet','xlsx_read_edited_cell','xlsx_edited_relationship','CellEntry','CellEntryValue','xlsx_cell_edit_fault','xlsx_plan_cell_entry','xlsx_cell_is_styled']
VOCABULARY=['finalize_sheet_identities','CUT_FILTERED','CUT_FILTERED_EN','ARRAY_RANGE_REQUIRED','ARRAY_RANGE_REQUIRED_EN','ARRAY_RANGE_REQUIRED_DE','ARRAY_CREATE_RANGE','ARRAY_CREATE_FORMULA','ARRAY_CREATE_UNAVAILABLE','ARRAY_CREATE_SHEET','ARRAY_COPY_RANGE_REQUIRED','ARRAY_COPY_RANGE_REQUIRED_EN','CLIPBOARD_DISJOINT_SELECTION','CLIPBOARD_DISJOINT_SELECTION_EN']

def kind_of(s,name):
    m=re.search(r'(?m)^(?:pub(?:\([^)]*\))?\s+)?(?:async\s+)?(?:const\s+(?=fn))?(fn|struct|enum|const|static)\s+%s\b'%name,mask(s))
    if not m: raise KeyError(name)
    return m.group(1)

ITEMS={}  # old path -> (crate, new path)
def moved(old_mod,name,crate,newmod): ITEMS[old_mod+(name,)]=(crate,newmod+(name,))
for n in VALUE_ITEMS: moved((),n,'D',())
for n in EDIT_ITEMS: moved((),n,'M',())
for n in VOCABULARY: moved(('edit_rules',),n,'D',('edit_vocabulary',))
for n in ['CELLS_DOMAIN','CELL_GRANULARITY','cell_id','parse_id']: moved(('clipboard',),n,'D',('selection',))
moved(('modes','edit'),'SELECT_CELLS_TOOL_ID','D',('selection',))
for n in ['GRID_ROW_MARGIN','GRID_COLUMN_MARGIN','grid_extent','sheet_extent']: moved(('modes','edit','windows','main'),n,'D',('selection',))
moved(('annotate',),'NoteSession','W',('note_session',))
for n in ['RulesSession','RulesPanel']: moved(('rules',),n,'W',('rules_session',))
for n in ['Draft','Field']: moved(('rules','model'),n,'W',('rules_session',))
moved(('drawings',),'DrawingSession','W',('drawing_session',))
moved(('print','view'),'PreviewSession','W',('preview_session',))
moved(('sheets','job'),'print_host','PR',('view',))
ITEMS[('grid_window','target')]=(None,('window_target','target'))

# ---------------------------------------------------------------- root facts
ROOTFILE=E+'/🦀️.rs'
root_src=get(ROOTFILE)
def use_leaves(s,depth0=True):
    m=mask(s); out=[]
    for a,b,ind,attrs,vis,tree in uses(s):
        if depth0 and depth_at(m,a)!=0: continue
        for segs,alias in leaves(tree): out.append((segs,alias,attrs,vis))
    return out
ALIASES={}  # root scope name -> absolute external path
for segs,alias,attrs,vis in use_leaves(root_src):
    name=alias or segs[-1]
    if segs[0] not in ('crate','super','self'): ALIASES[name]=segs
EXPORTED={alias or segs[-1] for segs,alias,attrs,vis in use_leaves(root_src) if vis=='pub' or vis.strip()=='pub'}
for name,segs in list(ALIASES.items()):
    while segs[0] in ALIASES and ALIASES[segs[0]]!=segs and segs[0]!=name: segs=ALIASES[segs[0]]+segs[1:]
    ALIASES[name]=segs
ROOT_ITEMS=set(re.findall(r'(?m)^(?:pub(?:\([^)]*\))?\s+)?(?:async\s+)?(?:const\s+(?=fn))?(?:fn|struct|enum|const|static)\s+([A-Za-z_0-9]+)',mask(root_src)))

def resolve_ext(path):
    """segments -> absolute old path relative to the base editor, or ('!', external path)"""
    if path[0]==P:
        rest=path[1:]
        if rest[:6]==BASEPATH: return rest[6:]
        return None
    return None

def locate(old):
    """absolute old path -> ('k', crate, path) | ('x', external path) | ('r', path)"""
    for n in range(len(old),0,-1):
        if old[:n] in ITEMS:
            k,new=ITEMS[old[:n]]
            return ('r',new+old[n:]) if k is None else ('k',k,new+old[n:])
    if not old: return ('r',())
    if old[0] in ALIASES: return ('x',ALIASES[old[0]]+old[1:])
    for n in range(len(old),0,-1):
        if old[:n] in MODULES:
            k,new=MODULES[old[:n]]; return ('k',k,new+old[n:])
    return ('r',old)

# ---------------------------------------------------------------- positions
class Pos:
    def __init__(s,old,crate,new,test=False): s.old,s.crate,s.new,s.test=old,crate,new,test

def position(old):
    loc=locate(old)
    if loc[0]=='k': return Pos(old,loc[1],loc[2])
    return Pos(old,None,old)

FILES={}  # path -> Pos
DECL=re.compile(r'(?m)^[ \t]*(#\[cfg\(test\)\]\s*)?(?:#\[path\s*=\s*"([^"]+)"\]\s*)?(?:pub(?:\([a-z]+\))?\s+)?mod\s+([a-z_0-9]+)\s*;')
def walk(path,old,test,crate_new=None):
    pos=position(old); pos.test=test
    FILES[path]=pos
    s=get(path); d=os.path.dirname(path)
    for h in DECL.finditer(mask(s,keep_strings=True)):
        name=h.group(3)
        if h.group(2): child=os.path.normpath(os.path.join(d,h.group(2)))
        else:
            child=d+'/'+name+'.rs'
            if not exists(child): child=d+'/'+name+'/mod.rs'
        if exists(child): walk(child,old+(name,),test or bool(h.group(1)))

walk(ROOTFILE,(),False)
walk(E+'/⚡️sheet-index/🦀️.rs',('sheet_index',),False)
walk(E+'/🎭️modes/✏️edit/🦀️.rs',('modes','edit'),False)
walk(E+'/🎭️modes/✏️edit/🪟️windows/🪟️main/🦀️.rs',('modes','edit','windows','main'),False)
# the viewer, the examples and the schema files of the root package read the editor through `crate::`
for f in json.load(open(os.path.dirname(os.path.abspath(__file__))+'/files-semio-s-artifact-stdio-xlsx-base.json'))['files']:
    p=f['path']
    if p.endswith('.rs') and p.startswith(B+'/') and p not in FILES and not p.startswith(E+'/') and '/📦️packages/' not in p:
        get(p); FILES[p]=Pos(('·root',),None,('·root',))
        d=os.path.dirname(p)+'/🧪️tests/🔬️unit/🦀️.rs'
        if exists(d): get(d); FILES[d]=Pos(('·root','tests'),None,('·root','tests'),True)
# modules renamed by their root declaration
RENAMES={'component':None}

LIBPOS=dict(FILES)

# ---------------------------------------------------------------- the refusal texts moved below the details pane
for f in [ROOTFILE,E+'/array-command-job.rs',E+'/automatic-spill.rs']:
    t=get(f)
    t=re.sub(r'\bedit_rules::(?=(%s)\b)'%'|'.join(VOCABULARY),'edit_vocabulary::',t)
    NEW[f]=t
f=E+'/array-command-job.rs'
NEW[f]=re.sub(r'\bedit_rules, ','edit_vocabulary, ',NEW[f])

# ---------------------------------------------------------------- extraction
def drop_text(p,items):
    rest,texts=take(get(p),items); NEW[p]=rest; return texts
def publish(text,all_fields=False):
    text=re.sub(r'(?m)^pub\((?:crate|super)\) ','pub ',text)
    text=re.sub(r'(?m)^((?:async )?(?:const )?fn|struct|enum|const|static) ',r'pub \1 ',text)
    if all_fields:
        text=re.sub(r'(?ms)^(pub struct \w+[^\{;(]*\{)(.*?)(^\})',lambda m:m.group(1)+re.sub(r'(?m)^    (?=[a-z_]+:)','    pub ',m.group(2))+m.group(3),text)
    return text

def items_of(p,names,impls=()):
    s=get(p)
    return [(kind_of(s,n),n) for n in names]+[('impl',n) for n in impls]

def used_uses(source,body,skip=()):
    """The use statements of `source` whose names occur in `body`."""
    code=mask(body); keep=[]
    for segs,alias,attrs,vis in use_leaves(get(source) if source not in ORIGINAL else ORIGINAL[source].replace('\r\n','\n')):
        name=alias or segs[-1]
        if segs[-1]=='self': name=alias or segs[-2]
        if name in skip: continue
        if segs[-1]=='*': continue
        need=r'(?<![A-Za-z0-9_.])%s::' if segs[0]=='crate' and segs[-2:-1]==('modes',) else r'(?<![A-Za-z0-9_.])%s\b'
        if re.search(need%re.escape(name),code): keep.append((segs,alias))
    return keep

def defined(s):
    return set(re.findall(r'\b(?:fn|struct|enum|const|static|trait|type)\s+([A-Za-z_0-9]+)',mask(s)))
GENERATED=set()
def emit_file(path,doc,sources,body,old):
    """A new file assembled from items of other files; its use lines are the sources' as far as needed."""
    uses_=[]; seen=set()
    for source in sources:
        for segs,alias in used_uses(source,body):
            name=alias or segs[-1]
            if name in seen or name in defined(body): continue
            seen.add(name)
            # relative paths keep meaning the source module
            uses_.append((absolute(segs,LIBPOS[source].old),alias))
    head=doc+'\n\n'
    text=head+(''.join(render('','','',[(to_source(segs),alias)])+'\n' for segs,alias in uses_))+'\n'+body.strip('\n')+'\n'
    NEW[path]=text; GENERATED.add(path)
    FILES[path]=position(old); LIBPOS[path]=FILES[path]

def absolute(segs,old):
    """A path written inside module `old` as ('§', old absolute path) or external segments."""
    if segs[0]=='crate':
        rest=segs[1:]
        if rest[:6]==BASEPATH: return ('§',)+rest[6:]
        if rest[:1]==('worksheet_pin',): return PIN+rest[1:]
        if rest[:6]==('standards','v_ecma_376','subsets','base','io')[:5]+('io',) or rest[:5]==('standards','v_ecma_376','subsets','base','io'): return IO+rest[5:]
        return segs
    if segs[0]=='super':
        n=0
        while n<len(segs) and segs[n]=='super': n+=1
        return ('§',)+old[:len(old)-n]+segs[n:]
    if segs[0]=='self': return ('§',)+old+segs[1:]
    if segs[0]==P:
        r=resolve_ext(segs)
        return ('§',)+r if r is not None else segs
    return segs

def to_source(segs):
    """Back into a spelling the generic rewrite understands."""
    return ('crate',)+BASEPATH+segs[1:] if segs and segs[0]=='§' else segs

# values
texts=drop_text(ROOTFILE,items_of(ROOTFILE,VALUE_ITEMS,['XlsxHostContext']))
emit_file(E+'/🔡️cell-value/🦀️.rs','//! 🔡️ Spelling, parsing and revision of one cell value, the host context of a command and the emissions that follow a\n//! recalculation.\n\n#![allow(async_fn_in_trait)]',[ROOTFILE],
    '#[path = "../🔤️formula-entry/🦀️.rs"]\npub mod formula_entry;\n#[path = "../🎨️cell-appearance/🦀️.rs"]\npub mod cell_appearance;\n#[path = "../🎯️cell-selection/🦀️.rs"]\npub mod selection;\n#[path = "../🧭️edit-rules/shared.rs"]\npub mod edit_vocabulary;\n\n'+publish('\n'.join(texts)),('cell_value',))
# cell edits
texts=drop_text(ROOTFILE,items_of(ROOTFILE,EDIT_ITEMS))
modules=''.join(f'#[path = "../{f}"]\npub mod {m};\n' for m,f in [('array_anchor_work','array-anchor-work.rs'),('array_command_job','array-command-job.rs'),('array_creation_publication','array-creation-publication.rs'),('array_creation_work','array-creation-work.rs'),('automatic_spill','automatic-spill.rs')])
emit_file(E+'/✒️cell-edit/🦀️.rs','//! ✒️ The mutations of one cell entry: typed text, an exact value or an array formula.\n\n#![allow(async_fn_in_trait)]',[ROOTFILE],
    modules+'\n#[cfg(test)]\n#[path = "."]\nmod table_formula_laws {\n    #[path = "../🗂️table-formulas/🧪️tests/🦀️.rs"]\n    mod tests;\n}\n\n'+publish('\n'.join(texts),all_fields=True),('cell_edit',))
# vocabulary
EDITRULES=E+'/🧭️edit-rules/🦀️.rs'
texts=drop_text(EDITRULES,items_of(EDITRULES,VOCABULARY))
emit_file(E+'/🧭️edit-rules/shared.rs','//! 🧭️ The refusals an edit of cells shares with the details pane, and the sheet identities an emission mints.',[EDITRULES],publish('\n'.join(texts)),('edit_vocabulary',))
# selection
CLIP=E+'/📋️clipboard/🦀️.rs'; MODE=E+'/🎭️modes/✏️edit/🦀️.rs'; MAIN=E+'/🎭️modes/✏️edit/🪟️windows/🪟️main/🦀️.rs'
texts=drop_text(CLIP,items_of(CLIP,['CELLS_DOMAIN','CELL_GRANULARITY','cell_id','parse_id']))
texts+=drop_text(MODE,items_of(MODE,['SELECT_CELLS_TOOL_ID']))
texts+=drop_text(MAIN,items_of(MAIN,['GRID_ROW_MARGIN','GRID_COLUMN_MARGIN','grid_extent','sheet_extent']))
emit_file(E+'/🎯️cell-selection/🦀️.rs','//! 🎯️ The interaction names, cell identifiers and extent of a worksheet grid.',[CLIP,MODE,MAIN],publish('\n'.join(texts)),('selection',))
# sessions
def session(source,names,impls,target,doc,old):
    texts=drop_text(source,items_of(source,names,impls))
    emit_file(target,doc,[source],publish('\n'.join(texts)),old)
ANNOTATE=E+'/📌️annotate/🦀️.rs'; RULES=E+'/🚦️rules/🦀️.rs'; MODEL=E+'/🚦️rules/model.rs'; DRAW=E+'/🖼️drawings/🦀️.rs'; PVIEW=E+'/🖨️print/view.rs'; SJOB=E+'/🗂️sheets/job.rs'
session(ANNOTATE,['NoteSession'],[],E+'/📌️annotate/session.rs','//! 🫧️ The window-local state of the note and link panel.',('note_session',))
texts=drop_text(RULES,items_of(RULES,['RulesSession','RulesPanel']))
texts+=drop_text(MODEL,items_of(MODEL,['Field','Draft'],['Draft']))
emit_file(E+'/🚦️rules/session.rs','//! 🫧️ The window-local state of the rules panel and the fields of its forms.',[RULES,MODEL],publish('\n'.join(texts)),('rules_session',))
session(DRAW,['DrawingSession'],[],E+'/🖼️drawings/session.rs','//! 🫧️ The window-local state of the picture and chart panel.',('drawing_session',))
session(PVIEW,['PreviewSession'],[],E+'/🖨️print/session.rs','//! 🫧️ The window-local state of the page preview.',('preview_session',))
# the host of a print
texts=drop_text(SJOB,items_of(SJOB,['print_host']))
carried=used_uses(SJOB,texts[0])
NEW[PVIEW]=NEW[PVIEW].rstrip('\n')+'\n\n'+texts[0].strip('\n')+'\n'
present={alias or segs[-1] for segs,alias,_,_ in use_leaves(NEW[PVIEW])}
add=[(to_source(absolute(segs,('sheets','job'))),alias) for segs,alias in carried if (alias or segs[-1]) not in present]
for n in ['XlsxHostContext','Host']:
    if n not in present and n not in {s[-1] for s,_ in add}:
        add.append((('crate',)+BASEPATH+(('XlsxHostContext',) if n=='XlsxHostContext' else ('print','layout','Host')),None))
def add_uses(path,lines):
    """Inserts use lines before the first item of a file."""
    s=NEW[path]; found=[u for u in uses(s) if depth_at(mask(s),u[0])==0]
    text=''.join(l+'\n' for l in lines)
    if found: at=found[0][0]
    else:
        m=re.match(r'(?:(?://!|#!)[^\n]*\n|\n)*',s); at=m.end()
    NEW[path]=s[:at]+text+s[at:]
if add: add_uses(PVIEW,[render('','','',[a]) for a in add])
# the target of a grid window command
GRID=E+'/🪟️grid-window/🦀️.rs'
texts=drop_text(GRID,items_of(GRID,['target']))
emit_file(E+'/🪟️grid-window/🎯️target.rs','//! 🎯️ Which grid window a panel command addresses, asked of every panel.',[GRID],publish(texts[0]).replace('super::','crate::'+'::'.join(BASEPATH)+'::'),('window_target',))
NEW[E+'/🪟️grid-window/🎯️target.rs']=re.sub(r'(?m)^use [^\n]*(?:DataSession|DrawingSession|FindSession|NoteSession|RulesSession|PreviewSession);\n','',NEW[E+'/🪟️grid-window/🎯️target.rs'])

# ---------------------------------------------------------------- module lines
BASELIB=B+'/📦️packages/🦀️rust/🦀️.rs'
def cut(path,pattern,replacement=''):
    new,n=re.subn(pattern,replacement,get(path),count=1,flags=re.M)
    if n!=1: raise SystemExit(f'no match in {path}: {pattern}')
    NEW[path]=new
def decl(name,file=None):
    head=r'^(?:#\[path = "[^"]*"\]\n)?(?:pub )?mod %s;\n(?:\n)?'%name
    return head
for name in ['automatic_spill','array_command_job','array_creation_work','array_creation_publication','array_anchor_work','formula_entry','cell_rules','written','table_formulas','typed_entry','clipboard','cell_format','cell_appearance','find','delimited','sheet_view','data','fill','annotate','rules','drawings','sheets','print']:
    cut(ROOTFILE,r'^(?:#\[path = "[^"]*"\]\n)(?:pub )?mod %s;\n\n?'%name)
cut(ROOTFILE,r'^(#\[path = "🪟️grid-window/🦀️\.rs"\]\npub mod grid_window;\n)','#[path = "🪟️grid-window/🎯️target.rs"]\npub mod window_target;\n')
cut(ROOTFILE,r'^#\[path = "🧮️selection-summary/🦀️\.rs"\]\npub mod selection_summary;\n\n?')
for name,file in [('workbook_commands','workbook'),('line_commands','lines')]:
    cut(ROOTFILE,r'^#\[path = "🎮️commands/%s\.rs"\]\npub mod %s;\n'%(file,name))
cut(BASELIB,r'^[ \t]*#\[path = "\.\./\.\./✏️editor/⚡️sheet-index/🦀️\.rs"\]\n[ \t]*pub mod sheet_index;\n')
for name in ['job','view']:
    cut(E+'/🗃️data/🦀️.rs',r'^#\[path = "%s\.rs"\]\npub mod %s;\n'%(name,name))
    cut(E+'/🔎️find/🦀️.rs',r'^pub mod %s;\n'%name)
cut(E+'/🗃️data/🦀️.rs',r'^#\[path = "session\.rs"\]\npub mod session;\n')
for name in ['job','surface']:
    cut(E+'/🗂️sheets/🦀️.rs',r'^#\[path = "%s\.rs"\]\npub mod %s;\n'%(name,name))
TF=E+'/🗂️table-formulas/🦀️.rs'
cut(TF,r'^#\[cfg\(test\)\]\n#\[path = "🧪️tests/🦀️\.rs"\]\nmod tests;\n\n?')
def move_tests(path):
    cut(path,r'^#\[cfg\(test\)\]\n#\[path = "[^"]*"\]\nmod tests;\n\n?')
move_tests(E+'/🔎️find/🦀️.rs'); move_tests(E+'/🗂️sheets/🦀️.rs')

# crate roots that are module files
def module_lines(path,lines):
    s=NEW[path]; m=re.search(r'(?m)^(?:pub )?mod |^#\[path',s)
    at=m.start() if m else len(s)
    NEW[path]=s[:at]+''.join(lines)+s[at:]
ANN=ANNOTATE
module_lines(ANN,['#[path = "../🗺️sheet-view/🦀️.rs"]\npub mod sheet_view;\n'])
module_lines(GRID,[f'#[path = "{f}"]\npub mod {m};\n' for m,f in [('data_session','../🗃️data/session.rs'),('drawing_session','../🖼️drawings/session.rs'),('find','../🔎️find/🦀️.rs'),('note_session','../📌️annotate/session.rs'),('preview_session','../🖨️print/session.rs'),('rules_session','../🚦️rules/session.rs'),('selection_summary','../🧮️selection-summary/🦀️.rs'),('sheet_index','../⚡️sheet-index/🦀️.rs')]])

def lib_file(crate,doc,body,sources,old):
    path=E+'/'+CRATES[crate][2]
    emit_file(path,doc,sources,body,old)
lib_file('N','//! 📝️ What one cell accepts and stores: data regions, table formulas, protection, validation, typed entry and formats.\n\n#![allow(async_fn_in_trait)]',
    ''.join(f'#[path = "../{f}/🦀️.rs"]\npub mod {m};\n' for m,f in [('cell_format','🎨️cell-format'),('cell_rules','🛡️cell-rules'),('data','🗃️data'),('table_formulas','🗂️table-formulas'),('typed_entry','🔢️typed-entry'),('written','✍️written')]),[],('cell_entry_lib',))
MODULES[('cell_entry_lib',)]=('N',()); FILES[E+'/📝️cell-entry/🦀️.rs']=Pos(('cell_entry_lib',),'N',())

def private_uses(path):
    return [(segs,alias) for segs,alias,attrs,vis in use_leaves(NEW[path]) if not vis and segs[-1]!='*']

def shim(module,children,tests,original,extra):
    """A module of a panel crate that stands where the parent module of the moved files stood."""
    moved_text=''.join(get(f) for f in children+[t for t in tests])
    lines=[]
    for segs,alias in use_leaves(NEW[original]) and private_uses(original):
        name=alias or segs[-1]
        if segs[-1]=='self': name=alias or segs[-2]
        if re.search(r'(?<![A-Za-z0-9_.])%s\b'%re.escape(name),mask(moved_text)):
            lines.append((to_source(absolute(segs,module)),alias))
    lines+=extra
    return lines
def shim_text(lines,children,tests):
    out=''.join('    '+render('','','',[l])+'\n' for l in lines)
    for f,name in children: out+=f'    #[path = "{f}"]\n    pub mod {name};\n'
    for f,name in tests: out+=f'    #[cfg(test)]\n    #[path = "{f}"]\n    mod {name};\n'
    return out
BASEC=('crate',)+BASEPATH
dm=E+'/🗃️data/🦀️.rs'; fm=E+'/🔎️find/🦀️.rs'; sm=E+'/🗂️sheets/🦀️.rs'
# panel crates
data_lines=shim(('data',),[E+'/🗃️data/job.rs',E+'/🗃️data/view.rs'],[],dm,[(BASEC+('data','*'),None),(BASEC+('data','collate'),None),(BASEC+('data','filter'),None),(BASEC+('data','sort'),None),(BASEC+('data','tables'),None)])
find_tests=[E+'/🔎️find/🧪️tests/🔬️unit/🦀️.rs']
find_lines=shim(('find',),[E+'/🔎️find/job.rs',E+'/🔎️find/view.rs'],find_tests,fm,[(BASEC+('find','*'),None),(BASEC+('find','session'),None)])
sheet_tests=[E+'/🗂️sheets/🧪️tests/🦀️.rs']
sheet_lines=shim(('sheets',),[SJOB,E+'/🗂️sheets/surface.rs'],sheet_tests,sm,[(BASEC+('sheets','*'),None),(BASEC+('sheets','duplicate'),None),(BASEC+('sheets','password'),None),(BASEC+('sheets','settings'),None)])

NEW[E+'/🗃️data/🎛️panels/🦀️.rs']=('//! 🎛️ Sort, filter, table, find and replace panels with their retained jobs.\n\n#![allow(async_fn_in_trait)]\n\n'
  '#[path = "."]\npub mod data {\n'+shim_text(data_lines,[('../job.rs','job'),('../view.rs','view')],[])+'}\n\n'
  '#[path = "."]\npub mod find {\n'+shim_text(find_lines,[('../../🔎️find/job.rs','job'),('../../🔎️find/view.rs','view')],[('../../🔎️find/🧪️tests/🔬️unit/🦀️.rs','tests')])+'}\n')
GENERATED.add(E+'/🗃️data/🎛️panels/🦀️.rs')
FILES[E+'/🗃️data/🎛️panels/🦀️.rs']=Pos(('panels',),'DP',())
NEW[E+'/🗂️sheets/🎛️panels/🦀️.rs']=('//! 🗂️ Sheet and print commands, dialogs and the retained job they share.\n\n#![allow(async_fn_in_trait)]\n\n'
  +''.join(render('','','',[l])+'\n' for l in sheet_lines)+'\n#[path = "../../🎮️commands/lines.rs"]\npub mod line_commands;\n#[path = "../job.rs"]\npub mod job;\n#[path = "../surface.rs"]\npub mod surface;\n#[path = "../../🎮️commands/workbook.rs"]\npub mod workbook_commands;\n\n#[cfg(test)]\n#[path = "../🧪️tests/🦀️.rs"]\nmod tests;\n')
GENERATED.add(E+'/🗂️sheets/🎛️panels/🦀️.rs')
FILES[E+'/🗂️sheets/🎛️panels/🦀️.rs']=Pos(('sheets','panels_lib'),'SP',())
MODULES[('sheets','panels_lib')]=('SP',())
# children and tests of the moved modules
for f,pos in [(E+'/🔎️find/🧪️tests/🔬️unit/🦀️.rs',Pos(('find','tests'),'DP',('find','tests'),True)),
              (E+'/🗂️sheets/🧪️tests/🦀️.rs',Pos(('sheets','tests'),'SP',('tests',),True)),
              (TF.replace('🦀️.rs','🧪️tests/🦀️.rs'),Pos(('table_formulas','tests'),'M',('table_formula_laws','tests'),True))]:
    get(f); FILES[f]=pos

# ---------------------------------------------------------------- test-only edits
AT=E+'/🎨️cell-appearance/🧪️tests/🦀️.rs'
t=get(AT)
t=t.replace('use crate::editor::xlsx::standards::v_ecma_376::subsets::base::XlsxEditor;\n','use crate::standards::v_ecma_376::subsets::base::io::import::deserializers::decode_xlsx;\n').replace('use semio_plugin::ArtifactEditor;\n','').replace('XlsxEditor::decode_natural_file(','decode_xlsx(')
NEW[AT]=t
def test_scope(source,test,module):
    """What `use super::*` gave the laws of `module`: its items, and the imports of `source` they read, from today's owners."""
    body=get(test)
    have={alias or segs[-1] for segs,alias,_,_ in use_leaves(body)}
    lines=['use crate::'+'::'.join(BASEPATH+module)+'::*;']
    lines+=[render('','','',[(to_source(absolute(segs,LIBPOS[source].old)),alias)]) for segs,alias in used_uses(source,body,skip=have)]
    return '\n'.join(lines)+'\n'
TFT=TF.replace('🦀️.rs','🧪️tests/🦀️.rs')
NEW[TFT]=get(TFT).replace('use super::*;\n',test_scope(TF,TFT,('table_formulas',)))

# the laws of written entries paste through the clipboard, so they run beside it
WR=E+'/✍️written/🦀️.rs'; WRT=E+'/✍️written/🧪️tests/🦀️.rs'
cut(WR,r'^#\[cfg\(test\)\]\n#\[path = "🧪️tests/🦀️\.rs"\]\nmod tests;\n\n?')
NEW[CLIP]=get(CLIP).rstrip('\n')+'\n\n#[cfg(test)]\n#[path = "."]\nmod written_laws {\n    #[path = "../✍️written/🧪️tests/🦀️.rs"]\n    mod tests;\n}\n'
BASEM_=('crate',)+BASEPATH
t=get(WRT)
assert 'use super::super::clipboard::{self, parse_id};\nuse super::*;\n' in t
NEW[WRT]=t.replace('use super::super::clipboard::{self, parse_id};\nuse super::*;\n','use crate as clipboard;\nuse semio_s_artifact_stdio_xlsx_base_cell_value::selection::parse_id;\n'+test_scope(WR,WRT,('written',)))
FILES[WRT]=Pos(('written','tests'),'CB',('written_laws','tests'),True)

# pub(crate)/pub(super) items other crates now read
def widen(path,names):
    for n in names:
        new,c=re.subn(r'(?m)^pub\((?:crate|super)\) ((?:async )?(?:const )?(?:fn|struct|enum|const|static) %s\b)'%n,r'pub \1',get(path))
        if not c: raise SystemExit(f'widen {path} {n}')
        NEW[path]=new
widen(CLIP,['plan_values','write_entries'])
widen(E+'/🎮️commands/workbook.rs',['FAULT_NOTICES','plan'])
widen(DRAW,['protected'])
widen(E+'/🗺️sheet-view/🦀️.rs',['Target','targets'])

# ---------------------------------------------------------------- rewrite
ROOTSCOPE_MODULES={k[0] for k in MODULES if len(k)==1}|ROOT_MODULES
def new_abs(loc):
    if loc[0]=='k': return cname(loc[1])+loc[2]
    if loc[0]=='x': return loc[1]
    return ('crate',)+BASEPATH+loc[1]

errors=[]
CHILD_MOVES={('rules',):[('model','Draft'),('model','Field')]}
def map_path(segs,pos,path,internal,extra_depth=0):
    """New spelling of one written path, or None when it stays."""
    head=segs[0]
    old_mod=pos.old+('·',)*extra_depth if pos else ()
    if head not in ('crate','super',P):
        if pos and segs[:2] in CHILD_MOVES.get(pos.old,()):
            loc=locate(pos.old+segs)
            return new_abs(loc)
        return None
    if head==P:
        r=resolve_ext(segs)
        if r is None: return None
        old=r
    else:
        a=absolute(segs,old_mod)
        if a[0]!='§': return a if a!=segs else None
        old=a[1:]
    if not old: return None
    glob=old[-1]=='*'
    if glob: old=old[:-1]
    if '·' in old: return None
    tail=('*',) if glob else ()
    if head==P or not internal:
        if old and old[0] in EXPORTED: return None
        loc=locate(old)
        if loc[0]=='k': return cname(loc[1])+loc[2]+tail
        if loc[0]=='x': return loc[1]+tail
        return None if loc[1]==old else (P,)+BASEPATH+loc[1]+tail
    loc=locate(old)
    here=pos.crate
    # a relative spelling that still names the target stays
    if head=='super':
        n=0
        while segs[n]=='super': n+=1
        q=pos.new+('·',)*extra_depth
        if n<=len(q):
            seen=q[:len(q)-n]+segs[n:]
            if glob: seen=seen[:-1]
            if loc[0]=='k' and loc[1]==here and seen==loc[2]: return None
            if loc[0]=='r' and here is None and seen==loc[1]: return None
            # the shim of a panel crate stands for the parent module
            if glob and n==1 and pos.new[:-1] in (('find',),('data',),()) and here in('DP','SP') : return None
            if glob and loc[0]=='k' and loc[1]==here and seen==loc[2]: return None
    if loc[0]=='x': return loc[1]+tail
    if loc[0]=='r':
        if here is not None:
            errors.append(f'{path}: {"::".join(segs)} needs the root crate')
            return None
        return None if (head=='crate' and loc[1]==old) else ('crate',)+BASEPATH+loc[1]+tail
    if loc[1]==here: return ('crate',)+loc[2]+tail
    return cname(loc[1])+loc[2]+tail

def inline_mods(m):
    spans=[]
    for h in re.finditer(r'\bmod\s+[a-z_0-9]+\s*\{',m):
        k=h.end()-1; b=0
        while k<len(m):
            if m[k]=='{': b+=1
            elif m[k]=='}':
                b-=1
                if not b: break
            k+=1
        spans.append((h.start(),k))
    return spans

PATH_RE=re.compile(r'(?<![A-Za-z0-9_:$])(crate|super|%s)((?:::(?:[A-Za-z_0-9]+))+)'%P)
def rewrite(path,pos,internal):
    s=get(path) if path not in NEW else NEW[path]
    m=mask(s); spans=inline_mods(m) if pos else []
    # generated panel roots spell their own inline modules
    depth=lambda at: 0 if path.endswith('🎛️panels/🦀️.rs') else sum(1 for a,b in spans if a<at<b)
    edits=[]; used=[]
    for a,b,ind,attrs,vis,tree in uses(s):
        used.append((a,b))
        items=leaves(tree); out=[]; changed=False
        d=depth(a)
        for segs,alias in items:
            if segs==('super','*') and internal and pos and pos.old==('data',):
                changed=True; continue
            if segs==('super','*') and internal and pos and pos.old==('automatic_spill',):
                changed=True; continue
            n=map_path(segs,pos,path,internal,d)
            if n is None: out.append((segs,alias)); continue
            changed=True
            name=segs[-1]
            if name=='self':
                if n[-1]=='self': n=n[:-1]
                if n[-1]!=segs[-2] and not alias: alias=segs[-2]
            elif n[-1]!=name and name!='*' and not alias: alias=name
            out.append((n,alias))
        if changed:
            edits.append((a,b,render(ind,attrs,vis+(' ' if vis and not vis.endswith(' ') else ''),out) if out else ''))
    for h in PATH_RE.finditer(m):
        if any(a<=h.start()<b for a,b in used): continue
        segs=(h.group(1),)+tuple(h.group(2).strip(':').split('::'))
        n=map_path(segs,pos,path,internal,depth(h.start()))
        if n is None: continue
        edits.append((h.start(),h.end(),'::'.join(n)))
    for a,b,text in sorted(edits,reverse=True):
        if text=='' and s[b:b+1]=='\n': b+=1
        s=s[:a]+text+s[b:]
    NEW[path]=s

# ---------------------------------------------------------------- bare names
MOVED_ITEMS={}  # bare name -> old path
for old,(k,new) in ITEMS.items():
    if old[-1]!='target': MOVED_ITEMS[old[-1]]=old
ROOT_NAMES=set(ALIASES)
def bound_names(s):
    return {alias or (segs[-2] if segs[-1]=='self' else segs[-1]) for segs,alias,_,_ in use_leaves(s)}
def occurs(code,name,modlike=False):
    if modlike: return re.search(r'(?<![A-Za-z0-9_.:])%s::'%name,code)
    for h in re.finditer(r'(?<![A-Za-z0-9_.])%s\b'%name,code):
        before=code[max(0,h.start()-2):h.start()]
        after=code[h.end():h.end()+2]
        if before=='::': continue
        if after.startswith(':') and after!='::': continue
        if name in ('cell_id','target','fault') and not after.lstrip().startswith('('): continue
        return True
    return False

def nonuse_code(s):
    m=mask(s)
    for a,b,*_ in reversed(uses(s)): m=m[:a]+' '*(b-a)+m[b:]
    return m

def bare(path,names,modules):
    """Imports what `path` reads by bare name and can no longer see."""
    s=NEW[path]; code=nonuse_code(s); have=bound_names(s)|defined(s)
    pos=FILES[path]; lines=[]
    # split modules are spelled out where they are read
    for mod in ('data','find','sheets','grid_window'):
        if mod not in modules or mod in have: continue
        def spell(h):
            old=(mod,)+tuple(h.group(0).split('::')[1:])
            loc=locate(old)
            if loc[0]=='r': return '::'.join(loc[1])
            if loc[0]=='k' and loc[1]==pos.crate: return '::'.join(('crate',)+loc[2])
            return '::'.join(new_abs(loc))
        for h in reversed(list(re.finditer(r'(?<![A-Za-z0-9_.:])%s(?:::[A-Za-z_0-9]+)+'%mod,code))):
            text=spell(h); s=s[:h.start()]+text+s[h.end():]
        NEW[path]=s; code=nonuse_code(s)
    for name in sorted(names):
        if name in have or not occurs(code,name): continue
        old=MOVED_ITEMS.get(name)
        loc=locate(old) if old else ('x',ALIASES[name])
        if loc[0]=='r': continue
        if loc[0]=='k' and loc[1]==pos.crate:
            target=('crate',)+loc[2]
        else: target=new_abs(loc)
        lines.append(render('','','',[(target,None if target[-1]==name else name)]))
    for mod in sorted(modules):
        if mod in have or mod in ('data','find','sheets','grid_window') or not occurs(code,mod,True): continue
        loc=locate((mod,))
        if loc[0]=='k':
            if loc[1]==pos.crate and loc[2]==(mod,) and not pos.new: continue
            target=(('crate',)+loc[2]) if loc[1]==pos.crate else new_abs(loc)
            lines.append(render('','','',[(target,None if target[-1]==mod else mod)]))
        elif loc[0]=='r' and pos.crate is None and pos.old:
            lines.append(render('','','',[(('crate',)+BASEPATH+(mod,),None)]))
        elif loc[0]=='x':
            lines.append(render('','','',[(loc[1],None if loc[1][-1]==mod else mod)]))
    if lines: add_uses(path,lines)

# 1. written paths of every file of the base editor
for path,pos in list(FILES.items()):
    rewrite(path,pos,True)
# 2. bare names
item_names=set(MOVED_ITEMS)
def under(path,mods):
    o=LIBPOS.get(path) or FILES[path]
    return any(o.old[:len(m)]==m for m in mods)
# root and generated files that were cut from the root
ROOTLIKE=[ROOTFILE,E+'/🔡️cell-value/🦀️.rs',E+'/✒️cell-edit/🦀️.rs',E+'/🗂️sheets/🦀️.rs']
for path in [ROOTFILE,E+'/🔡️cell-value/🦀️.rs',E+'/✒️cell-edit/🦀️.rs']:
    bare(path,item_names,ROOTSCOPE_MODULES)
bare(E+'/✒️cell-edit/🦀️.rs',ROOT_NAMES,set())
# files inheriting the root scope through `use super::*`
def merged_scope(paths,target):
    """Imports into `target` for every root-scope name the module tree below it reads."""
    code=''.join(nonuse_code(NEW[p]) for p in paths)
    fake=target
    s=NEW[fake]; have=set()
    for p in paths: have|=bound_names(NEW[p]) if p==target else set()
    local=set()
    for p in paths: local|=defined(NEW[p])
    lines=[]; pos=FILES[target]
    for name in sorted(item_names|ROOT_NAMES):
        if name in have or name in local or not occurs(code,name): continue
        if any(name in bound_names(NEW[p]) for p in paths): 
            if not any(occurs(nonuse_code(NEW[p]),name) and name not in bound_names(NEW[p]) for p in paths): continue
        old=MOVED_ITEMS.get(name); loc=locate(old) if old else ('x',ALIASES[name])
        if loc[0]=='r': errors.append(f'{target}: inherits root item {name}'); continue
        tgt=(('crate',)+loc[2]) if loc[0]=='k' and loc[1]==pos.crate else new_abs(loc)
        lines.append(render('','','',[(tgt,None if tgt[-1]==name else name)]))
    for mod in sorted(ROOTSCOPE_MODULES):
        if mod in have or mod==pos.old[0] or not occurs(code,mod,True): continue
        loc=locate((mod,))
        if loc[0]!='k': continue
        tgt=(('crate',)+loc[2]) if loc[1]==pos.crate else new_abs(loc)
        lines.append(render('','','',[(tgt,None if tgt[-1]==mod else mod)]))
    if lines: add_uses(target,lines)
data_core=[E+'/🗃️data/'+f for f in ['🦀️.rs','collate.rs','filter.rs','sort.rs','tables.rs','🧪️tests/🔬️unit/🦀️.rs']]
merged_scope(data_core,dm)
merged_scope([E+'/automatic-spill.rs'],E+'/automatic-spill.rs')
NEW[E+'/🗃️data/session.rs']=re.sub(r'(?m)^use (?:super|[a-z_0-9]+(?:::[a-z_0-9]+)*::data)::\*;\n\n?','',NEW[E+'/🗃️data/session.rs'])
# names extracted from a module, still read inside it
def units(prefix): return [p for p,pos in FILES.items() if (LIBPOS.get(p) or pos).old[:len(prefix)]==prefix]
MODULE_NAMES=collections.defaultdict(set)
for old,(k,new) in ITEMS.items():
    if len(old)>1 and old[-1]!='target': MODULE_NAMES[old[:-1]].add(old[-1])
for mod,names in MODULE_NAMES.items():
    top=mod[:2] if mod[0]=='modes' else mod[:1]
    for p in units(mod[:1] if mod[0]!='modes' else mod):
        if p in GENERATED and not p.endswith('/🧪️tests/🦀️.rs'): continue
        code=nonuse_code(NEW[p]); have=bound_names(NEW[p])|defined(NEW[p]); pos=FILES[p]; lines=[]
        for name in sorted(names):
            if name in have or not occurs(code,name): continue
            loc=locate(mod+(name,))
            tgt=(('crate',)+loc[2]) if loc[1]==pos.crate else new_abs(loc)
            lines.append(render('','','',[(tgt,None if tgt[-1]==name else name)]))
        if lines: add_uses(p,lines)
# items that moved and that generated files read
def generated_bare(path,names):
    bare(path,names,set())
for p in [E+'/🔡️cell-value/🦀️.rs',E+'/✒️cell-edit/🦀️.rs',E+'/🎯️cell-selection/🦀️.rs',E+'/🧭️edit-rules/shared.rs',E+'/🚦️rules/session.rs',E+'/🪟️grid-window/🎯️target.rs']:
    generated_bare(p,item_names if p!=E+'/✒️cell-edit/🦀️.rs' else item_names|ROOT_NAMES)

# ---------------------------------------------------------------- pruning
def prune(path,gone_text):
    """Drops imports that only the cut items read."""
    s=NEW[path]; gone=mask(gone_text)
    tree=LIBPOS[path].old if path!=ROOTFILE else None
    code=nonuse_code(s)
    if tree is not None:
        for p,pos in FILES.items():
            if p!=path and pos.old[:len(tree)]==tree and '·' not in pos.old and 'use super::*' in NEW.get(p,''): code+=nonuse_code(NEW[p])
    edits=[]
    for a,b,ind,attrs,vis,tree in uses(s):
        if vis: continue
        out=[]; changed=False
        for segs,alias in leaves(tree):
            name=alias or (segs[-2] if segs[-1]=='self' else segs[-1])
            if name!='*' and name!='_' and re.search(r'\b%s\b'%name,gone) and not re.search(r'\b%s\b'%name,code): changed=True
            else: out.append((segs,alias))
        if changed: edits.append((a,b,render(ind,attrs,'',out) if out else ''))
    for a,b,t in sorted(edits,reverse=True):
        if not t and s[b:b+1]=='\n': b+=1
        s=s[:a]+t+s[b:]
    NEW[path]=s
def removed(path): 
    now=NEW[path]; return '\n'.join(l for l in ORIGINAL[path].replace('\r\n','\n').split('\n') if l not in now)
for p in [ROOTFILE,EDITRULES,CLIP,MODE,MAIN,ANNOTATE,RULES,MODEL,DRAW,PVIEW,SJOB,GRID]:
    prune(p,removed(p))

# ---------------------------------------------------------------- moved items read through a module name
QUALIFIED={}
for old,(k,new) in ITEMS.items():
    for start in range(len(old)-1):
        QUALIFIED.setdefault(old[start:],set()).add(old)
for old in [('data','job'),('data','view'),('data','session'),('find','job'),('find','view'),('find','session'),('sheets','job'),('sheets','surface')]:
    QUALIFIED.setdefault(old,set()).add(old)
def qualified(path):
    s=NEW[path]; code=nonuse_code(s); edits=[]; pos=FILES.get(path)
    heads={k[0] for k in MODULES}|{'main','edit'}
    for a,b,ind,attrs,vis,tree in uses(s):
        items=leaves(tree)
        if not any(segs[0] in heads and QUALIFIED.get(segs) for segs,_ in items): continue
        out=[]
        for segs,alias in items:
            hits=QUALIFIED.get(segs) if segs[0] in heads else None
            if hits and len(hits)==1:
                loc=locate(next(iter(hits)))
                segs=(('crate',)+loc[2]) if loc[0]=='k' and pos and loc[1]==pos.crate else new_abs(loc)
            out.append((segs,alias))
        edits.append((a,b,render(ind,attrs,vis,out)))
    for h in re.finditer(r'(?<![A-Za-z0-9_:$.])[a-z_][a-z_0-9]*(?:::[A-Za-z_0-9]+)+',code):
        segs=tuple(h.group(0).split('::'))
        if segs[0] in ('crate','super',P) or segs[0].startswith('semio_'): continue
        for n in range(len(segs),1,-1):
            hits=QUALIFIED.get(segs[:n])
            if not hits or len(hits)!=1: continue
            loc=locate(next(iter(hits)))
            target=(('crate',)+loc[2]) if loc[0]=='k' and pos and loc[1]==pos.crate else new_abs(loc)
            edits.append((h.start(),h.start()+len('::'.join(segs[:n])),'::'.join(target))); break
    for a,b,t in sorted(edits,reverse=True): s=s[:a]+t+s[b:]
    NEW[path]=s
for p in list(NEW):
    if p.endswith('.rs'): qualified(p)
# panel modules import the root scope their moved files read through `use super::*`
def panel_scope(module,children,core):
    code=''.join(nonuse_code(NEW[p]) for p in children)
    local=set().union(*(defined(NEW[p]) for p in core))
    provided=set().union(*(bound_names(NEW[p]) for p in core))
    own=[bound_names(NEW[p])|defined(NEW[p]) for p in children]
    path=E+'/🗃️data/🎛️panels/🦀️.rs'
    block=NEW[path].split(f'pub mod {module} {{\n')[1].split('\n}\n')[0]
    have={alias or segs[-1] for segs,alias,_,_ in use_leaves(block.replace('\n    ','\n').lstrip(),depth0=False)}
    lines=[]
    for name in sorted(item_names|ROOT_NAMES|(ROOTSCOPE_MODULES-ROOT_MODULES-{module})):
        modlike=name in ROOTSCOPE_MODULES
        reads=[p for p,o in zip(children,own) if name not in o and occurs(nonuse_code(NEW[p]),name,modlike)]
        if not reads or name in have or name in local: continue
        old=MOVED_ITEMS.get(name)
        loc=locate(old) if old else locate((name,))
        if loc[0]=='r': errors.append(f'{path}: {module} needs root item {name}'); continue
        target=(('crate',)+loc[2]) if loc[0]=='k' and loc[1]=='DP' else new_abs(loc)
        lines.append('    '+render('','','',[(target,None if target[-1]==name else name)])+'\n')
    NEW[path]=NEW[path].replace(f'pub mod {module} {{\n',f'pub mod {module} {{\n'+''.join(lines),1)
panel_scope('data',[E+'/🗃️data/job.rs',E+'/🗃️data/view.rs'],data_core[:-1])
panel_scope('find',[E+'/🔎️find/job.rs',E+'/🔎️find/view.rs',find_tests[0]],[fm,E+'/🔎️find/session.rs'])

# ---------------------------------------------------------------- one name, one meaning per file
def top_defined(s):
    m=mask(s)
    return {h.group(2) for h in re.finditer(r'\b(fn|struct|enum|const|static|trait|type|mod)\s+([A-Za-z_0-9]+)',m) if depth_at(m,h.start())==0 and not (h.group(1)=='mod' and m[h.end():].lstrip().startswith('{'))}
def dedupe(path):
    s=NEW[path]; m=mask(s); local=top_defined(s); seen={}; edits=[]
    for a,b,ind,attrs,vis,tree in uses(s):
        if depth_at(m,a)!=0: continue
        out=[]; changed=False
        for segs,alias in leaves(tree):
            name=alias or (segs[-2] if segs[-1]=='self' else segs[-1])
            if name in ('*','_'): out.append((segs,alias)); continue
            full=segs[:-1] if segs[-1]=='self' else segs
            if name in local and not vis: changed=True; continue
            if name in seen and not attrs:
                if seen[name]!=full: errors.append(f'{path}: {name} imported twice: {"::".join(seen[name])} and {"::".join(full)}')
                changed=True; continue
            seen[name]=full; out.append((segs,alias))
        if changed: edits.append((a,b,render(ind,attrs,vis+(' ' if vis and not vis.endswith(' ') else ''),out) if out else ''))
    for a,b,t in sorted(edits,reverse=True):
        if not t and s[b:b+1]=='\n': b+=1
        s=s[:a]+t+s[b:]
    NEW[path]=s
for p in list(NEW):
    if p.endswith('.rs') and '🎛️panels' not in p and NEW[p]!=ORIGINAL.get(p,'').replace('\r\n','\n'): dedupe(p)

# tests of the root read what the root no longer imports
for p,pos in list(FILES.items()):
    if pos.test and pos.crate is None and len(pos.old)==1 and '·' not in pos.old and 'use super::*' in NEW[p]:
        kept=bound_names(NEW[ROOTFILE])
        bare(p,(item_names|ROOT_NAMES)-kept,set())

# ---------------------------------------------------------------- consumers outside the base editor
def consumers():
    seen=set()
    for base in (ROOT,I):
        for top in (X,'🌎️hub/🧩️compositions/🗄️stdio'):
            for d,ds,ns in os.walk(base+'/'+top):
                ds[:]=[x for x in ds if x not in('target','node_modules','🗑️generated')]
                for n in ns:
                    if n.endswith('.rs'): seen.add(os.path.relpath(d+'/'+n,base))
    return sorted(seen)
EXTERNAL=[]
for p in consumers():
    if p in NEW and p in FILES: continue
    text=read(p)
    if P+'::' not in text: continue
    EXTERNAL.append(p)
    original=get(p)
    rewrite(p,None,False)
    # glob imports of a module that lost names
    lines=[]
    s=NEW[p]; code=nonuse_code(s); have=bound_names(s)|defined(s)
    for segs,alias,_,_ in use_leaves(original,depth0=False):
        if segs[0]!=P or segs[-1]!='*': continue
        r=resolve_ext(segs)
        if r is None: continue
        mod=r[:-1]
        candidates={}
        if mod==():
            candidates={n:MOVED_ITEMS[n] for n in item_names if len(MOVED_ITEMS[n])==1}
            candidates.update({n:(n,) for n in ALIASES})
        else:
            candidates={o[-1]:o for o in ITEMS if o[:-1]==mod}
        for name,old in sorted(candidates.items()):
            if name in have or not occurs(code,name): continue
            loc=locate(old)
            if loc[0]=='r': continue
            have.add(name); tgt=new_abs(loc)
            lines.append(render('','','',[(tgt,None if tgt[-1]==name else name)]))
        if mod==():
            for name in sorted(ROOTSCOPE_MODULES-ROOT_MODULES):
                if name in have or not occurs(code,name,True): continue
                for h in reversed(list(re.finditer(r'(?<![A-Za-z0-9_.:])%s(?:::[A-Za-z_0-9]+)+'%name,nonuse_code(NEW[p])))):
                    loc=locate(tuple(h.group(0).split('::')))
                    if loc[0]!='r': NEW[p]=NEW[p][:h.start()]+'::'.join(new_abs(loc))+NEW[p][h.end():]
    if lines: add_uses(p,lines)
    if NEW[p]==original.replace('\r\n','\n'): del NEW[p]; del ORIGINAL[p]; EXTERNAL.remove(p)


# ---------------------------------------------------------------- output
shutil.rmtree(OUT+'/tree',ignore_errors=True); shutil.rmtree(OUT+'/base',ignore_errors=True)
changed=[]
for p,text in NEW.items():
    original=ORIGINAL.get(p)
    if original is not None:
        if '\r\n' in original: text=text.replace('\n','\r\n')
        if text==original: continue
        os.makedirs(os.path.dirname(OUT+'/base/'+p),exist_ok=True)
        open(OUT+'/base/'+p,'w',encoding='utf-8',newline='').write(original)
    os.makedirs(os.path.dirname(OUT+'/tree/'+p),exist_ok=True)
    open(OUT+'/tree/'+p,'w',encoding='utf-8',newline='').write(text)
    changed.append(p)
json.dump({'version':1,'id':'split-base','lane':'agent','title':'Split of the XLSX base crate','bases':{p:__import__('hashlib').sha256(ORIGINAL[p].encode()).hexdigest() for p in changed if p in ORIGINAL},'deletes':[]},open(OUT+'/stage.json','w'),ensure_ascii=False,indent=1)
print('changed',len(changed),'external',len(EXTERNAL))
for e in sorted(set(errors)): print('ERROR',e.replace(E+'/',''))
