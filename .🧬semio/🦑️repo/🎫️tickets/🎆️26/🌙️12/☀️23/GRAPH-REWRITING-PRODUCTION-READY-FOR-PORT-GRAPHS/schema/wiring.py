"""One-off edit of the module mounts, registries and re-exports for the new mutation set."""
import os, re, sys
sys.path.insert(0, os.path.dirname(__file__))
from leaves import M
R = "✏️s/🔌️plugins/🔱️trinity/🗿️artifacts/♻️rewriting/"
ANY = R + "🏅️standards/🔖️1/🪆️subsets/✳️any/"
new = [(m["kind"].replace("-", "_"), m["dir"], m["name"], m["kind"]) for m in M]
OLD = ["edit_lhs", "edit_rhs"]
C = "semio_s_artifact_trinity_rewriting_"

def edit(path, fn):
    text = open(path).read()
    open(path, "w").write(fn(text))

def drop_block(text, header):
    """Removes `#[path = "."]`-prefixed or bare `pub mod header {...}` with its attributes."""
    at = text.find(f"pub mod {header} {{")
    if at < 0:
        return text
    start = text.rfind("\n", 0, at) + 1
    while True:
        previous = text.rfind("\n", 0, start - 1) + 1
        if text[previous:start].strip().startswith(("#[", "//")):
            start = previous
        else:
            break
    depth, index = 0, text.index("{", at)
    while True:
        depth += {"{": 1, "}": -1}.get(text[index], 0)
        if depth == 0:
            break
        index += 1
    return text[:start] + text[index + 1:].lstrip("\n")

# model: text and binary identities
def model(text):
    for lane in ("binary", "text"):
        block = "".join(f'#[path = "../../🚪️io/{ {"binary": "💾️binary", "text": "📝️text"}[lane]}/🧬️mutations/{d}/🦀️.rs"]\n                            pub mod {mod};\n                            ' for mod, d, _, _ in new)
        text = re.sub(r'#\[path = "[^"]*/👉️edit-rhs/🦀️\.rs"\]\n\s*pub mod edit_rhs;\n\s*(?=)', block, text, count=1) if False else text
    for mod in OLD:
        text = re.sub(r'\s*#\[path = "[^"]*🧬️mutations/[^"/]*/🦀️\.rs"\]\s*pub mod ' + mod + ";", "", text)
    for lane, folder in (("binary", "💾️binary"), ("text", "📝️text")):
        marker = f'#[path = "../../🚪️io/{folder}/🧬️mutations/📐️change-rule-layout-point/🦀️.rs"]'
        block = "".join(f'#[path = "../../🚪️io/{folder}/🧬️mutations/{d}/🦀️.rs"]\n                            pub mod {mod};\n                            ' for mod, d, _, _ in new)
        text = text.replace(marker, block + marker)
    return text
edit(R + "🏅️standards/🔖️1/🪆️subsets/✳️any/📦️packages/🦀️rust/🦀️.rs", model)

# mut-any: the leaf owners; surfaces move to the editor crate
def mut_any(text):
    for mod in OLD:
        text = drop_block(text, mod)
    text = drop_block(text, "viewer")
    mounts = "".join(f'''                        #[path = "."]
                        pub mod {mod} {{
                            #[path = "../../../{d}/🦀️.rs"]
                            mod component;
                            pub use component::*;
                            #[path = "../../../{d}/🔺️diff/🦀️.rs"]
                            pub mod diff;
                            #[path = "../../../{d}/↩️inverse/🦀️.rs"]
                            pub mod inverse;
                        }}
''' for mod, d, _, _ in new)
    mounts += "".join(f'''                        pub use {C}operations_placeholder;
''' for _ in [])
    head = f"                        pub use {C}model::standards::v1::subsets::any::schema::mutations::support;\n"
    marker = '                    pub mod mutations {\n'
    return text.replace(marker, marker + head + mounts, 1)
edit(ANY + "🧬️schema/🧬️mutations/📦️packages/🦀️rust/🪞️mirror/🦀️.rs", mut_any)

# operations: aggregate re-exports; editor and viewer surfaces move to the editor crate
def operations(text):
    for mod in OLD + ["editor", "viewer"]:
        text = drop_block(text, mod)
    mounts = "".join(f'''                        #[path = "."]
                        pub mod {mod} {{
                            pub use {C}mut_any::standards::v1::subsets::any::schema::mutations::{mod}::*;
                            pub use {C}mut_any::standards::v1::subsets::any::schema::mutations::{mod}::diff;
                            pub use {C}mut_any::standards::v1::subsets::any::schema::mutations::{mod}::inverse;
                        }}
''' for mod, _, _, _ in new)
    marker = '                        #[path = "."]\n                        pub mod change_parameter_binding {'
    return text.replace(marker, mounts + marker, 1)
edit(ANY + "🧬️schema/⚙️operations/📦️packages/🦀️rust/🪞️mirror/🦀️.rs", operations)

# registries of the text and binary aggregates
names = [(m[0], m[2], m[1], m[3]) for m in new]
def text_registry(text):
    for mod in OLD:
        text = re.sub(r'\s*\("Edit(Lhs|Rhs)", ' + mod + r'::TEXT_OPCODE\),', "", text)
        text = re.sub(r'\n+pub use ' + C + r'model::standards::v1::subsets::any::io::text::mutations::' + mod + ";", "", text)
    rows = "".join(f'    ("{name}", {mod}::TEXT_OPCODE),\n' for mod, name, _, _ in names)
    text = text.replace('    ("ChangeParameterBinding", change_parameter_binding::TEXT_OPCODE),\n', rows + '    ("ChangeParameterBinding", change_parameter_binding::TEXT_OPCODE),\n')
    return text.rstrip("\n") + "\n\n" + "\n".join(f"pub use {C}model::standards::v1::subsets::any::io::text::mutations::{mod};" for mod, _, _, _ in names) + "\n"
edit(ANY + "🚪️io/📝️text/🧬️mutations/🦀️.rs", text_registry)

def binary_registry(text):
    for mod, name in (("edit_lhs", "EditLhs"), ("edit_rhs", "EditRhs")):
        text = re.sub(r'\n\s*\("' + name + '", ' + mod + r'::BINARY_TAG\),', "", text)
        text = re.sub(r'\n\s*' + name + r'\(value\) => borrow\(value, ' + mod + r'::BINARY_TAG\),', "", text)
        text = re.sub(r'\n+pub use ' + C + r'model::standards::v1::subsets::any::io::binary::mutations::' + mod + ";", "", text)
    rows = "".join(f'    ("{name}", {mod}::BINARY_TAG),\n' for mod, name, _, _ in names)
    text = text.replace('    ("ChangeParameterBinding", change_parameter_binding::BINARY_TAG),\n', rows + '    ("ChangeParameterBinding", change_parameter_binding::BINARY_TAG),\n')
    arms = "".join(f'        {name}(value) => borrow(value, {mod}::BINARY_TAG),\n' for mod, name, _, _ in names)
    text = text.replace('        ChangeParameterBinding(value) =>', arms + '        ChangeParameterBinding(value) =>')
    uses = "\n".join(f"pub use {C}model::standards::v1::subsets::any::io::binary::mutations::{mod};" for mod, _, _, _ in names)
    return text.replace("mod native_codec {", uses + "\n\nmod native_codec {")
edit(ANY + "🚪️io/💾️binary/🧬️mutations/🦀️.rs", binary_registry)
