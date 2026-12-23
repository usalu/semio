# 🏷️ Labels the `solver` and `restart` inputs of the two wfc2d mutation payload schemas that carry them.
import glob, re, sys

LABELS = {"solver": ("Solver", "Löser"), "restart": ("Restart", "Neustart")}
ARTIFACT = "✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/◻️2d"

for mutation in ("⚙️change-solver", "🔁️replace-content"):
    (path,) = glob.glob(f"{ARTIFACT}/🏅️standards/*/🪆️subsets/*/🧬️schema/🧬️mutations/{mutation}/🧬️schema/🔣️.json")
    text = open(path, encoding="utf-8").read()
    for key, (en, de) in LABELS.items():
        pattern = re.compile(rf'^( *)"{key}": \{{\n( *)"type": "object",\n', re.M)

        def labelled(match):
            outer, inner = match.group(1), match.group(2)
            step = inner[len(outer):]
            return (f'{outer}"{key}": {{\n{inner}"type": "object",\n{inner}"x-semio-ui": {{\n{inner}{step}"label": {{\n'
                    f'{inner}{step}{step}"en": "{en}",\n{inner}{step}{step}"de": "{de}"\n{inner}{step}}}\n{inner}}},\n')

        text, count = pattern.subn(labelled, text)
        if count != 1:
            sys.exit(f"{path}: {count} places for {key}")
    open(path, "w", encoding="utf-8").write(text)
    print("labelled", path)
