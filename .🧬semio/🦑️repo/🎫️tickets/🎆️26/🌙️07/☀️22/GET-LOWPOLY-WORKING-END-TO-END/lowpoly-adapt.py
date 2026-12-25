"""🩹 Adapts lowpoly's live sources in the private copy ~/.lp/src to its frozen framework: the transient parameter of the window measures and the bilingual label of named layouts came later. Each step does nothing once the copy holds the newer framework. Usage: lowpoly-adapt.py"""
import pathlib, re
root = pathlib.Path.home() / ".lp/src"
editor = root / "✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor"


def rewrite(path, pattern, replacement):
    path.write_text(re.sub(pattern, replacement, path.read_text()))


plugin = root / "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin"
measures = next(match for path in plugin.rglob("*.rs") for match in re.findall(r"fn window_measures_with_request_context\([^)]*\)", path.read_text(errors="ignore")))
if "TransientView" not in measures:
    rewrite(editor / "🕹️play-app/🦀️.rs", r"(fn window_measures_with_request_context\([^)]*?)_transient: &semio_plugin::TransientView<'_, LowpolyTransient>, ", r"\1")
layout = root / "🧰️framework/🔨️modules/🖱️ui/📜️declaration/📐️layout/🧭️layout-contract/🏷️named-layout/🦀️.rs"
if "label: LocalizedLabel" not in layout.read_text():
    rewrite(editor / "🎭️modes/🎨️paint/🦀️.rs", r'(create_named_layout\(\s*[\w:]+,\s*)LocalizedLabel::native\("([^"]*)", "([^"]*)"\)', r'\1"\2 / \3"')
