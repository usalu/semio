"""⌨️ Check the native keyboard chord's source route against neutral cases."""

import json
from pathlib import Path

root = Path(__file__).resolve().parents[7]
source = root / "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🖐️pointer/⌨️keyboard-and-palette/⌨️keyboard/🦀️.rs"
text = source.read_text()
start = text.index("if is_context_menu_chord(&action, modifiers)")
end = text.index("if self.input.overlay_state", start)
route = text[start:end]
assert "open_world3d_suggestions_at" in route
assert 'window_declares_action(&self.docs, &self.plugins, &id, "openVortexSuggestions")' in text
assert "context_menu_unpointed = true" in route
assert "self.open_context_menu(x, y, hit).await" in route
pointer = (root / "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🍱️view-chrome/🖱️pointer-input/🦀️.rs").read_text()
dock = (root / "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/⚓️dock/🧰️window-actions-and-commands/🦀️.rs").read_text()
assert 'suggestions_owned.then(|| self.input.world3d_suggestions_request' in pointer
assert 'self.mounted_window(docs, plugins, id)' in dock
assert 'semio_framework::window_kind_actions(&session.app, kind)' in dock
for case in json.loads(Path(__file__).with_name("🔣️native-world-keyboard-menu.json").read_text()):
    expected = ("suggestions" if case["marker"] == "hovered" else "notice") if case["suggestionsDeclared"] else "context"
    assert case["route"] == expected
print("native keyboard context route: five neutral cases")
