# Regenerates tree/ for the shell-pointer -> shell-activation split from the live files.
import os, re, hashlib, shutil
REPO = '/Users/ueli/Documents/semio'
WORK = os.path.dirname(os.path.abspath(__file__))
TREE = os.path.join(WORK, 'tree')
E = '🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine'
T = E + '/🎯️targets/🧊️wgpu'
S = E + '/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging'
P = S + '/🖐️pointer'
OLD = T + '/🖐️shell-pointer'
NEW = T + '/🎇️shell-activation'
NS = S + '/🎇️activation'
bases = {}

def load(p):
    b = open(os.path.join(REPO, p), 'rb').read()
    bases[p] = hashlib.sha256(b).hexdigest()
    return b.decode()

def save(p, s):
    bases.setdefault(p, 'new')
    f = os.path.join(TREE, p)
    os.makedirs(os.path.dirname(f), exist_ok=True)
    open(f, 'w').write(s)

def sub(s, old, new, count=1):
    assert s.count(old) == count, (old, s.count(old))
    return s.replace(old, new)

def item(s, pattern):
    """Span of the item whose signature line matches `pattern`, with its docs and attributes, ending at its closing brace."""
    m = re.search(r'(?m)^( *)' + pattern + r'[^\n]*\n', s)
    assert m, pattern
    a = m.start()
    while a and s[s.rfind('\n', 0, a - 1) + 1:a].strip().startswith(('///', '#[')):
        a = s.rfind('\n', 0, a - 1) + 1
    if m[0].rstrip().endswith((';', '}')):
        return a, m.end()
    b = s.index('\n' + m[1] + '}\n', m.end() - 1) + len(m[1]) + 3
    return a, b

def take(s, patterns):
    """Removes the items from `s` and returns them in file order."""
    spans = sorted(item(s, p) for p in patterns)
    got = [s[a:b].rstrip() for a, b in spans]
    for a, b in reversed(spans):
        s = s[:a].rstrip(' \n') + '\n' + ('\n' if not s[b:].lstrip('\n').startswith('}') else '') + s[b:].lstrip('\n')
    return s, got

def method(name):
    return r'(?:pub(?:\([^)]*\))? )?(?:async )?fn ' + name + r'\b'

shutil.rmtree(TREE, ignore_errors=True)

# ---- moved files
def retarget(s):
    s = s.replace("PointerCtx<'ctx>", "ActivationCtx<'ctx>")
    s = s.replace('self.canvas_edit_allowed_at(', 'canvas_edit_allowed_at(self.docs, self.dock, self.input, ')
    return s.replace('self.canvas_edit_allowed(', 'canvas_edit_allowed(self.docs, self.dock, ')

pump_p = P + '/⌨️keyboard-and-palette/🔎️pump-activation/🦀️.rs'
save(pump_p, retarget(load(pump_p)))
menu_p = P + '/🍔️menu-bar/🦀️.rs'
save(menu_p, retarget(load(menu_p)))
ident_p = P + '/🔖️identity-and-types/🦀️.rs'
ident = load(ident_p)
a = ident.index('//! ')
b = ident.index('use ', a)
ident = ident[:a] + "//! 🖐️ `shell-activation` staging of `identity-and-types`: the context-menu rows, their shortcut hints and the shell's own overlay field ids.\n\n" + ident[b:]
save(ident_p, ident)

# ---- context menu out of deferred-menus
CONTEXT_METHODS = ['open_context_menu', 'release_suggestion_search', 'focus_suggestion_trace', 'sync_suggestion_submenu']
dm_p = P + '/⌨️keyboard-and-palette/🔁️deferred-menus/🦀️.rs'
dm, const = take(load(dm_p), [r'const CONTEXT_MENU_TREE_HIT_DOMAIN\b'])
dm, ctx = take(dm, [method(n) for n in CONTEXT_METHODS])
dm = dm.replace(', the owed refresh and the context menu.', ' and the owed refresh.')
save(NS + '/🍔️context-menu/🦀️.rs',
     "//! 🍔️ The context menu: opening it at a point and keeping its suggestion submenu and popup in step. See [`super`].\n\nuse super::*;\n\n"
     + '\n'.join(const) + "\n\n//#region ShellInput\nimpl<'ctx> ActivationCtx<'ctx> {\n" + retarget('\n\n'.join(ctx)) + "\n}\n//#endregion ShellInput\n")

# ---- canvas edit gate out of access-and-routing
ac_p = P + '/🖱️pointer-input/♿️access-and-routing/🦀️.rs'
ac, gate = take(load(ac_p), [method('canvas_edit_allowed'), method('canvas_edit_allowed_at')])
gate = '\n\n'.join(gate)
gate = re.sub(r'fn canvas_edit_allowed\(&self, ', 'fn canvas_edit_allowed(docs: &DocumentState, dock: &ShellDockState, ', gate)
gate = re.sub(r'fn canvas_edit_allowed_at\(&self, ', 'fn canvas_edit_allowed_at(docs: &DocumentState, dock: &ShellDockState, shell_input: &ShellInputState, ', gate)
gate = gate.replace('self.canvas_edit_allowed(', 'canvas_edit_allowed(docs, dock, ').replace('self.docs.', 'docs.').replace('self.dock.', 'dock.').replace('self.input.', 'shell_input.')
assert not re.search(r'\bself\b', gate), gate
gate = '\n'.join(l[4:] if l.startswith('    ') else l for l in gate.split('\n'))
for name, doc in [('canvas_edit_allowed', "🖼️ Whether the window's kind takes canvas pointer edits."), ('canvas_edit_allowed_at', '🎯️ Whether the canvas under the point belongs to a window that takes pointer edits.')]:
    a, _ = item(gate + '\n', method(name))
    if not gate[a:].startswith('///'):
        gate = gate[:a] + f'/// {doc}\n' + gate[a:]
save(NS + '/🖼️canvas-edit/🦀️.rs', "//! 🖼️ The canvas edit gate shared by the pointer routes and the tree drop. See [`super`].\n\nuse super::*;\n\n" + gate + '\n')

# ---- remaining old files: route calls to moved methods
DELEGATED = ['activate_search_item', 'activate_find_item', 'dispatch_widget_drag_values', 'finish_tree_drag', 'open_context_menu', 'canvas_edit_allowed_at']
moved_src = load(pump_p) + load(menu_p) + '\n'.join(ctx)
MOVED = re.findall(r'(?m)^    (?:pub(?:\([^)]*\))? )?(?:async )?fn (\w+)', moved_src)
ROUTED = [n for n in MOVED if n not in DELEGATED]

def route(s):
    s = s.replace('self.canvas_edit_allowed(', 'canvas_edit_allowed(self.docs, self.dock, ')
    for name in ROUTED:
        # an argument borrowed from `self` must be bound before `as_activation` takes the whole of `self`
        s = re.sub(r'(?m)^( *)(self\.' + name + r'\()&(self\.[^;\n]*?\.clone\(\))(\)[^\n]*)$', lambda m: f'{m[1]}let path = {m[3]};\n{m[1]}{m[2]}&path{m[4]}', s)
        for m in re.finditer(r'self\.' + name + r'\(([^;\n]*)', s):
            assert 'self.' not in m[1].split('.await')[0], ('argument borrows self', name, m[0])
        s = s.replace(f'self.{name}(', f'self.as_activation().{name}(')
    return s

mod_p = P + '/⌨️keyboard-and-palette/🦀️.rs'
mod_src, n = re.subn(r'\n#\[path = "🔎️pump-activation/🦀️\.rs"\]\nmod (\w+);\n(?:pub use \1::[^\n]*;\n)?', '', load(mod_p))
assert n == 1
save(mod_p, mod_src)
moved_files = {pump_p, menu_p, ident_p, mod_p}

def mounted(root_path):
    stack = [os.path.normpath(os.path.join(os.path.dirname(root_path), m)) for m in re.findall(r'#\[path = "(\.\./[^"]+)"\]', open(os.path.join(REPO, root_path)).read())]
    while stack:
        p = stack.pop()
        yield p
        f = os.path.join(TREE, p)
        s = open(f if os.path.exists(f) else os.path.join(REPO, p)).read()
        stack += [os.path.normpath(os.path.join(os.path.dirname(p), c)) for c in re.findall(r'#\[path = "([^"]+)"\]', s)]

bd_rel = P + '/🧺️bundle/🦀️.rs'
rewritten = {dm_p: dm, ac_p: ac}
for p in mounted(OLD + '/🦀️.rs'):
    if p in moved_files - {mod_p} or p == bd_rel:
        continue
    before = rewritten.get(p) or (mod_src if p == mod_p else open(os.path.join(REPO, p)).read())
    after = route(before)
    if p in rewritten or after != before:
        if p not in bases:
            load(p)
        save(p, after)
print('routed methods:', ROUTED)

# ---- old bundle: bridge and delegates
bd_p = P + '/🧺️bundle/🦀️.rs'
bd = load(bd_p)
fields = re.findall(r'^    pub (\w+): &', bd, re.M)
assert len(fields) == 15
reborrow = ''.join(f'            {f}: &mut *self.{f},\n' for f in fields)

def bridge(mark, name, crate):
    return f"\n    /// {mark} The same components as a `{name}Ctx`, for calling a use case of the lower crate `{crate}`.\n    pub fn as_{'_'.join(w.lower() for w in re.findall('[A-Z][a-z]*', name))}(&mut self) -> {name}Ctx<'_> {{\n        {name}Ctx {{\n{reborrow}        }}\n    }}\n"

delegates = '''
    /// 🔎️ Activates the quick-search row at `index`.
    pub async fn activate_search_item(&mut self, index: usize) -> Result<(), String> {
        self.as_activation().activate_search_item(index).await
    }

    /// 🔍️ Activates the find row at `index`.
    pub async fn activate_find_item(&mut self, index: usize) -> Result<(), String> {
        self.as_activation().activate_find_item(index).await
    }

    /// 🎚️ Dispatches the live value of the dragged widget.
    pub async fn dispatch_widget_drag_values(&mut self, input: &InputState<ActionDescriptor>) -> Result<(), String> {
        self.as_activation().dispatch_widget_drag_values(input).await
    }

    /// 🌳️ Drops the dragged tree row.
    pub async fn finish_tree_drag(&mut self, x: f32, y: f32, input: &mut InputState<ActionDescriptor>) -> Result<(), String> {
        self.as_activation().finish_tree_drag(x, y, input).await
    }

    /// 🍔️ Opens the context menu at the point.
    pub async fn open_context_menu(&mut self, x: f32, y: f32, hit: Option<HitTarget<ActionDescriptor>>) {
        self.as_activation().open_context_menu(x, y, hit).await;
    }

    /// 🎯️ Whether the canvas under the point takes pointer edits.
    pub fn canvas_edit_allowed_at(&self, x: f32, y: f32, input: &InputState<ActionDescriptor>) -> bool {
        canvas_edit_allowed_at(self.docs, self.dock, self.input, x, y, input)
    }
'''
bd = sub(bd, "    }\n}\n//#endregion 🛍️PointerCtx", "    }\n" + bridge('🛍️', 'Activation', 'shell-activation') + delegates + "}\n//#endregion 🛍️PointerCtx")
save(bd_p, bd)

# ---- new bundle
nb = """//! 🎇️ `shell-activation` bundle: `ActivationCtx`, the borrowed split of the `ShellState` composer that every use-case method of this crate runs on (PLAN-RENDERER-WGPU-CRATES.md 7.2.3).
//!
//! Each field borrows one component of the composer, so a method touches only the components it names and borrow splitting stays field-precise. Methods of lower use-case crates are reached through the explicit `as_<crate>` bridges, which reborrow the same components.

use super::*;

//#region 🎇️ActivationCtx
/// 🎇️ The borrowed component split of one `ShellState` for the `shell-activation` use cases; `ActivationCtx::of` is the only constructor from the composer.
pub struct ActivationCtx<'a> {
""" + ''.join(l + '\n' for l in re.findall(r'^    pub \w+: &.*$', bd, re.M)) + """}

impl<'a> ActivationCtx<'a> {
    /// 🎇️ Splits the composer into its components.
    pub fn of(shell: &'a mut ShellState) -> Self {
        Self {
""" + ''.join(f'            {f}: &mut shell.{f},\n' for f in fields) + "        }\n    }\n" + bridge('🎇️', 'Actions', 'shell-actions') + bridge('🎇️', 'Session', 'shell-session') + bridge('🎇️', 'WindowActions', 'shell-window-actions') + "}\n//#endregion 🎇️ActivationCtx\n"
save(NS + '/🧺️bundle/🦀️.rs', nb)

# ---- new crate root
def rel(p):
    return '../../../' + p[len(E) + 1:]
mounts = [('bundle', NS + '/🧺️bundle/🦀️.rs', True), ('canvas_edit', NS + '/🖼️canvas-edit/🦀️.rs', True),
          ('context_menu', NS + '/🍔️context-menu/🦀️.rs', False), ('pump_activation', pump_p, True),
          ('menu_bar', menu_p, True), ('identity_and_types', ident_p, True)]
root = """//! 🎇️ Shell activation: what a press, chord or settle step sets off — the context menu and menu bar, palette and find rows, panel tabs, app keybindings, drops and the settle pump crossing.
//!
//! 🧭️ Native and wasm32: the staging modules of the Shell element tree (`🐚️Shell/🎯️targets/🧊️wgpu/📥️staging`) are mounted here; `shell-pointer` builds on this crate and re-exports it.

use semio_renderer_wgpu_shell_actions::{ActionsCtx, keybinding_unowned_text_v1, settle_watch_verdict};
use semio_renderer_wgpu_shell_async::debug_log;
use semio_renderer_wgpu_shell_chrome_state::{ChromeState, format_keybinding_shortcut};
use semio_renderer_wgpu_shell_commands::CommandState;
use semio_renderer_wgpu_shell_directory::DirectoryState;
use semio_renderer_wgpu_shell_doc_open::OpeningState;
use semio_renderer_wgpu_shell_dock::ShellDockState;
use semio_renderer_wgpu_shell_docs::{DocumentState, FRAMEWORK_COMMAND_CATEGORY_TAB_PREFIX, FRAMEWORK_TOOL_PANEL_TAB_PREFIX, SHELL_MENU_COMPACT_CONTROL_ID, SHELL_MENU_CONTROLLER_ID, SHELL_MENU_CONTROL_PREFIX, ShellMenuBarMenu};
use semio_renderer_wgpu_shell_history::HistoryState;
use semio_renderer_wgpu_shell_input::{CANVAS_VIEW_CONTROLLER, ContextMenuItem, ContextMenuState, ContextMenuSurfaceResolution, OverlayState, SUGGESTION_SUBMENU_CLOSE_ACTION, SUGGESTION_SUBMENU_OPEN_ACTION, ShellInputState, SuggestionHover, SuggestionKind, SuggestionSearch, set_submenu_children, suggestion_popup_owns_window, suggestion_popup_title, suggestion_rows, suggestion_submenu_target, text_selection_menu_items, tree_hit_item_id, with_suggestion_submenu};
use semio_renderer_wgpu_shell_plugins::{PendingExtensionInvocation, PluginState};
use semio_renderer_wgpu_shell_prefs::{PrefsState, command_address_stable_key};
use semio_renderer_wgpu_shell_session::{FRAMEWORK_CATEGORY_COMMAND_ID, SessionCtx, ShellShortcut};
use semio_renderer_wgpu_shell_state::ShellState;
use semio_renderer_wgpu_shell_surfaces::{SettleState, ShellSettleStep, SurfaceState, TutorialState, World3dComputeStatus};
use semio_renderer_wgpu_shell_sync::SyncState;
use semio_renderer_wgpu_shell_vocab::shell_chrome_string;
use semio_renderer_wgpu_shell_window_actions::{KEYBINDING_UNOWNED_CODE, SHELL_SETTLE_STALL_STEPS, ShellSettleVerdict, WindowActionsCtx, WindowScopeInstanceV1, WindowScopeTargetKindV1, merge_committed_args, scope_action_to_window, window_action_definition};
use semio_renderer_wgpu_shell_windows::{PanelAnchor, WindowState};
use semio_framework::kernel::UiDirtyScope;
use semio_ui_declaration::layout::ActionDescriptor;
use semio_ui_theme::geometry::Rect;
use semio_ui_wgpu_input::{HitTarget, InputState, PointerModifiers};
use serde_json::Value;
use std::collections::HashMap;

"""
for name, path, export in mounts:
    root += f'#[path = "{rel(path)}"]\nmod staged_activation__{name};\n' + (f'pub use staged_activation__{name}::*;\n' if export else '')
save(NEW + '/🦀️.rs', root)

# ---- old crate root
old_p = OLD + '/🦀️.rs'
old = load(old_p)
for name in ['menu_bar', 'identity_and_types']:
    old, n = re.subn(r'#\[path = "[^"]*"\]\nmod staged_pointer__%s;\npub use staged_pointer__%s::\*;\n' % (name, name), '', old)
    assert n == 1
old = sub(old, 'use semio_framework::ViewModel;\n', 'pub use semio_renderer_wgpu_shell_activation::*;\nuse semio_framework::ViewModel;\n')

# drop explicit imports nothing left in the old crate names
def old_sources():
    out = []
    for mm in re.finditer(r'#\[path = "(\.\./\.\./\.\./[^"]+)"\]', old):
        stack = [E + '/' + mm[1][9:]]
        while stack:
            p = stack.pop()
            f = os.path.join(TREE, p)
            s = open(f if os.path.exists(f) else os.path.join(REPO, p)).read()
            out.append(s)
            stack += [os.path.normpath(os.path.join(os.path.dirname(p), c)) for c in re.findall(r'#\[path = "([^"]+)"\]', s)]
    return '\n'.join(out)
body = re.sub(r'//[^\n]*', '', old_sources())
dropped = []
def prune(mm):
    head, names, tail = mm[1], mm[2], mm[3]
    items = [x.strip() for x in names.split(',')] if names.startswith('{') is False else []
    return mm[0]
lines = old.split('\n')
keep = []
for line in lines:
    mm = re.match(r'^use (semio_[\w:]+?|std::collections|serde_json|store_sync::sync)::(\{(.*)\}|\w+);$', line)
    if not mm:
        keep.append(line)
        continue
    path, names = mm[1], [x.strip() for x in (mm[3] if mm[3] is not None else mm[2]).split(',')]
    traits = {'ToValue', 'ViewModel'}
    used = [n for n in names if n in traits or re.search(r'\b%s\b' % n.split(' as ')[-1], body)]
    dropped += [n for n in names if n not in used]
    if used:
        keep.append(f'use {path}::{used[0]};' if len(used) == 1 else f'use {path}::{{{", ".join(used)}}};')
old = '\n'.join(keep)
print('dropped old imports:', dropped)
save(old_p, old)

# ---- manifests
toml_p = OLD + '/📦️packages/🦀️rust/Cargo.toml'
toml = load(toml_p)
newsrc = root + '\n'.join(open(os.path.join(TREE, p)).read() for _, p, _ in mounts)
newsrc = re.sub(r'//[^\n]*', '', newsrc)
main = toml[toml.index('[dependencies]\n') + 15:toml.index("\n[target.")].strip().split('\n')
deps = [l for l in main if re.search(r'\b%s\b' % l.split(' =')[0].replace('-', '_'), newsrc)]
names = [l.split(' =')[0] for l in deps]
feats = re.search(r'^testkit = \[(.*)\]$', toml, re.M)[1]
newfeats = [f for f in re.findall(r'"([^"]+)"', feats) if f.split('/')[0] in names]
header = toml[:toml.index('[features]')]
header = sub(header, 'name = "semio-renderer-wgpu-shell-pointer"', 'name = "semio-renderer-wgpu-shell-activation"')
header = sub(header, 'id = "os-renderer-wgpu-shell-pointer"', 'id = "os-renderer-wgpu-shell-activation"')
header = sub(header, 'Shell use-cases: pointer, keyboard, accessibility events and the settle driver', 'Shell use-cases: context menu and menu bar, palette and keybinding activation, drops and the settle pump crossing')
save(NEW + '/📦️packages/🦀️rust/Cargo.toml', header + '[features]\ntestkit = [' + ', '.join(f'"{f}"' for f in newfeats) + ']\n\n[dependencies]\n' + '\n'.join(deps) + '\n')
if 'semio_framework_pack_json' not in body:
    toml = re.sub(r'(?m)^semio-framework-pack-json = .*\n', '', toml)
toml = sub(toml, 'testkit = [', 'testkit = ["semio-renderer-wgpu-shell-activation/testkit", ')
toml = sub(toml, 'semio-renderer-wgpu-shell-actions = {', 'semio-renderer-wgpu-shell-activation = { path = "../../../🎇️shell-activation/📦️packages/🦀️rust" }\nsemio-renderer-wgpu-shell-actions = {')
save(toml_p, toml)
save(NEW + '/📦️packages/🦀️rust/📋️project.json', load(OLD + '/📦️packages/🦀️rust/📋️project.json').replace('shell-pointer', 'shell-activation'))
del bases[OLD + '/📦️packages/🦀️rust/📋️project.json']

# ---- source-reading tests
rt_p = T + '/🧯️test-support/📜️repo-text/🦀️.rs'
rt = load(rt_p)
rt, n = re.subn(r'(\n    "🎯️targets/🧊️wgpu/🖐️shell-pointer/🦀️\.rs",)', r'\n    "🎯️targets/🧊️wgpu/🎇️shell-activation/🦀️.rs",\1', rt)
assert n == 1, n
save(rt_p, rt)

fx_p = T + '/🏗️compiler/🌐️wasm/🧪️tests/🧫️fixtures/🔣️.json'
fx = load(fx_p)
rx = re.compile(r'( *)\{\n( *"manifest": "[^"]*)🖐️shell-pointer(/[^"]*",\n *"name": "semio-renderer-wgpu-shell-)pointer"\n( *)\},?\n')
mm = rx.search(fx)
entry = f'{mm[1]}{{\n{mm[2]}🎇️shell-activation{mm[3]}activation"\n{mm[4]}}},\n'
save(fx_p, fx[:mm.start()] + entry + fx[mm.start():])

open(os.path.join(WORK, 'bases.txt'), 'w').write(''.join(f'{h}  {p}\n' for p, h in bases.items()))
