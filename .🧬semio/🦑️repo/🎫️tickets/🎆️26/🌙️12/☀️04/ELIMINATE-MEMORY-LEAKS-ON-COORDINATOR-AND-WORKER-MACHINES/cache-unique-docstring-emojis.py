"""Gives every docstring of one file a leading emoji no other docstring of that file uses: a repeated emoji is replaced by the next unused one of a pool. Usage: python3 cache-unique-docstring-emojis.py <file>..."""
import re
import sys

POOL = "🧭️ 🪪️ 🎟️ 🧲️ 🪝️ 🧷️ 📍️ 🗝️ 🧿️ 🔮️ 🪐️ 🌡️ 🧬️ 🪵️ 🌿️ 🍃️ 🌾️ 🪴️ 🪨️ 🧊️ 💧️ 🌊️ 🌀️ 🎈️ 🎯️ 🎲️ 🧩️ 🪁️ 🧵️ 🧶️ 🪡️ 👣️ 🦉️ 🐝️ 🦋️ 🐚️ 🪸️ 🧱️ 🪜️ 🛟️ ⚓️ 🪣️ 🧺️ 🫙️ 🏺️ 🎴️ 🪙️ 💎️ 🔩️ ⚙️ 🗜️ ⚖️ 🪛️ 🔧️ 🪚️ ⛓️ 🔭️ 🔬️ 🩺️ 🩹️ 🪞️ 🪟️ 🪤️ 📯️ 🔋️ 🔌️ 💡️ 🔦️ 🕯️ 📒️ 📙️ 📗️ 📘️ 📕️ 📓️ 📃️ 📜️ 📄️ 📑️ 🔖️".split()

for path in sys.argv[1:]:
    text = open(path, encoding="utf-8").read()
    used, out = set(), []
    for line in text.split("\n"):
        found = re.search(r"/\*\* (\S+?) ", line)
        if found:
            emoji = found.group(1)
            if emoji in used:
                emoji = next(candidate for candidate in POOL if candidate not in used and candidate not in text)
                line = line.replace("/** " + found.group(1) + " ", "/** " + emoji + " ", 1)
            used.add(emoji)
        out.append(line)
    open(path, "w", encoding="utf-8").write("\n".join(out))
