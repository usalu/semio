from pathlib import Path

base = Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin")
changes = {}
def change(path, old, new, expected=1):
    file = base / path
    text = changes.get(file, file.read_text())
    assert text.count(old) == expected, (file, old, text.count(old), expected)
    changes[file] = text.replace(old, new)

root = "🧵️retained-command/🔄️full-operation/🦀️.rs"
change(root, "    pub config_generation: u64,", "    pub config_generation: u64,\n    pub checks_source_revision: [u8; 32],\n    pub checks_source_config_generation: u64,")
emission = "🧵️retained-command/🔄️full-operation/📥️emission/🦀️.rs"
change(emission, "config_generation:frontier.config_generation,draft_generation:", "config_generation:frontier.config_generation,checks_source_revision:frontier.canonical_revision,checks_source_config_generation:frontier.config_generation,draft_generation:", 2)
typed = "🧵️instance/📨️dispatch/📥️staging/⌨️typed-command/🦀️.rs"
change(typed, "                config_generation,\n                draft_generation,", "                config_generation,\n                checks_source_revision: canonical_base_revision,\n                checks_source_config_generation: config_generation,\n                draft_generation,")
inline = "🧵️instance/🧾️typed-operations/📥️staging/📬️publication/🖱️inline-interaction-and-latest-wins/🦀️.rs"
change(inline, "                config_generation: generations[1],", "                config_generation: generations[1],\n                checks_source_revision: canonical_revision,\n                checks_source_config_generation: generations[1],")
retirement = "🧪️tests/♻️publication-retirement-authority/🦀️.rs"
change(retirement, "config_generation:0,draft_generation:0", "config_generation:0,checks_source_revision:[0;32],checks_source_config_generation:0,draft_generation:0")
change(retirement, "config_generation:app.stores.config_store.generation_now(),draft_generation:", "config_generation:app.stores.config_store.generation_now(),checks_source_revision:revision,checks_source_config_generation:app.stores.config_store.generation_now(),draft_generation:")
change(retirement, "        config_generation: 0,", "        config_generation: 0, checks_source_revision: revision, checks_source_config_generation: 0,")
for path, count in [("🧪️tests/🔬️app-typed-command-full-operation/📌️document-cancellation-and-latest-wins-keys/🦀️.rs",1),("🧪️tests/🔬️app-typed-command-full-operation/🚫️cancellation-publication-boundaries/🦀️.rs",1),("🧪️tests/🔬️app-typed-command-full-operation/⚖️slot-and-publication-fairness/🦀️.rs",3),("🧪️tests/🔬️plugin-runtime-plugin-builder-contract/🪟️mounted-owned-child/📦️driver/🦀️.rs",1)]:
    change(path, "config_generation: 0,", "config_generation: 0, checks_source_revision: revision, checks_source_config_generation: 0,", count)
frontier = "🧵️retained-command/🪟️mounted/♻️frontier/🦀️.rs"
change(frontier, "config_generation:0,draft_generation:0", "config_generation:0,checks_source_revision:[0;32],checks_source_config_generation:0,draft_generation:0")
test = "👷️job/📨️emission/🎟️capture/🧪️tests/🦀️.rs"
change(test, "frontier.canonical_revision=[0x31;32];frontier.artifact_generation=7;", "frontier.canonical_revision=[0x31;32];frontier.artifact_generation=7;frontier.config_generation=13;")
change(test, " type Children=semio_plugin_decl_views::child_view::ChildContentView;", "  {let owner=mounted.as_mut().unwrap();assert_eq!(owner.checks_source_revision,[0x31;32]);assert_eq!(owner.checks_source_config_generation,13);owner.canonical_revision=[0x62;32];owner.config_generation=77;assert_eq!(owner.checks_source_revision,[0x31;32]);assert_eq!(owner.checks_source_config_generation,13);owner.canonical_revision=[0x31;32];owner.config_generation=13;}\n  type Children=semio_plugin_decl_views::child_view::ChildContentView;")
for file, text in changes.items(): file.write_text(text)
print("Updated",len(changes),"source units")
