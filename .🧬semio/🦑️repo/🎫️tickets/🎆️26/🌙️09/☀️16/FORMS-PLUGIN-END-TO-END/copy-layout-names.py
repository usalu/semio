"""🏷️ The frozen framework takes plain layout names: replaces the localized names of the two Forms layouts in the copy and fails when a name is neither form: copy-layout-names.py <copy>"""
import os, sys
modes = os.path.join(sys.argv[1], "✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes")
for mode, english, german in (("✍️fill", "Fill Form", "Formular ausfüllen"), ("📨️responses", "Responses", "Antworten")):
    path = os.path.join(modes, mode, "🦀️.rs")
    text = open(path).read()
    localized, plain = f'LocalizedLabel::native("{english}", "{german}")', f'create_named_layout(LAYOUT, "{english}"'
    text = text.replace(f"create_named_layout(LAYOUT, {localized}", plain)
    if plain not in text: sys.exit(f"{mode}: no layout name found")
    open(path, "w").write(text)
