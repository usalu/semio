"""One-off rewrite of the two facades' mutation, io, editor and viewer re-exports."""
import os, sys
sys.path.insert(0, os.path.dirname(__file__))
from leaves import M

R = "✏️s/🔌️plugins/🔱️trinity/🗿️artifacts/♻️rewriting/"
C = "semio_s_artifact_trinity_rewriting_"
new = [m["kind"].replace("-", "_") for m in M]

def span(text, header):
    """Byte range of `pub mod header {...}` including its leading attributes."""
    at = text.index(f"pub mod {header} {{")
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
            return start, index + 1
        index += 1

def replace(text, header, body):
    a, b = span(text, header)
    return text[:a] + body + text[b:]

EDITOR = f'''#[path = "."]
pub mod editor {{
    #[path = "."]
    pub mod rewriting {{
        pub use {C}editor::editor::rewriting::*;

        #[path = "."]
        pub mod examples {{
            #[path = "."]
            pub mod demo_session {{
                pub use {C}layout::editor::rewriting::examples::demo_session::*;
            }}
        }}
    }}
}}'''
VIEWER = f'''#[path = "."]
pub mod viewer {{
    #[path = "."]
    pub mod rewriting {{
        pub use {C}editor::viewer::rewriting::*;
        pub use {C}layout::viewer::rewriting::{{config, presence}};
    }}
}}'''

path = R + "🦀️.rs"
text = open(path).read()
a, _ = span(text, "edit_lhs")
_, b = span(text, "edit_rhs")
mounts = "".join(f'''#[path = "."]
                        pub mod {m} {{
                            pub use {C}mut_any::standards::v1::subsets::any::schema::mutations::{m}::*;

                            pub use {C}mut_any::standards::v1::subsets::any::schema::mutations::{m}::diff;
                            pub use {C}mut_any::standards::v1::subsets::any::schema::mutations::{m}::inverse;
                        }}
                        ''' for m in new)
text = text[:a] + "                        " + mounts.rstrip() + "\n" + text[b:]
text = text.replace(f'''                    pub use {C}tests_narrows_lhs::standards::v1::subsets::any::io::*;''', f'''                    pub use {C}operations::standards::v1::subsets::any::io::*;''')
a, _ = span(text, "binary")
_, b = span(text, "text")
text = text[:a] + f'''                    pub mod binary {{
                        pub use {C}operations::standards::v1::subsets::any::io::binary::*;
                        pub use {C}schema::standards::v1::subsets::any::io::binary::diff;
                        pub use {C}model::standards::v1::subsets::any::io::binary::inferences;
                    }}
                    pub mod sqlite {{
                        pub use {C}layout::standards::v1::subsets::any::io::sqlite::*;
                        pub use {C}inferences::standards::v1::subsets::any::io::sqlite::snapshot;
                    }}
                    pub mod text {{
                        pub use {C}operations::standards::v1::subsets::any::io::text::*;
                        pub use {C}layout::standards::v1::subsets::any::io::text::inferences;
                    }}''' + text[b:]
text = replace(text, "editor", EDITOR)
text = replace(text, "viewer", VIEWER)
text = text.replace("graph_manifest::rewrite_lhs", "graph_manifest::rewrite_rule")
open(path, "w").write(text)

path = R + "🏅️standards/🔖️1/📦️packages/🦀️rust/🪞️mirror/🦀️.rs"
text = open(path).read()
a, b = span(text, "editor")
editor = f'''#[path = "."]
pub mod editor {{
    #[path = "."]
    pub mod rewriting {{
        pub use {C}editor::editor::rewriting::*;
        #[cfg(test)]
        #[path = "../../../🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🦀️.rs"]
        pub mod tests;
    }}
}}'''
text = text[:a] + editor + text[b:]
text = replace(text, "viewer", VIEWER.replace(f"\n        pub use {C}layout::viewer::rewriting::{{config, presence}};", ""))
open(path, "w").write(text)
