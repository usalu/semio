exec(open("apply.py", encoding="utf-8").read())
listed = [line.split(" ", 1) for line in open("prev-xlsx-rebased.list", encoding="utf-8").read().splitlines()]
for number, path in listed:
    rel = path[len(R) + 1:]
    new = open(f"prev-xlsx-rebased/{number}", encoding="utf-8").read()
    before = {p: open(p, encoding="utf-8").read() for p in targets(rel)}
    same = len({v for p, v in before.items()}) == 1
    print(number, "same" if same else "DIFF", rel[-50:])
    put(rel, new)
for name in ["✍️editing/🅱️bold", "✍️editing/🖋️italic", "✍️editing/〰️underline", "✍️editing/➖️strikethrough"] + ["📊️data/" + n for n in "↔️align-center ➡️align-right 🔝️align-top ↕️align-middle 🔚️align-bottom 🔄️wrap-text 👈️indent-decrease 👉️indent-increase ➕️decimals-increase ➖️decimals-decrease 🔼️sort-ascending 🔽️sort-descending".split()]:
    source = open(f"{N}/🧰️framework/🔨️modules/🖼️assets/🔣️icons/{name}.svg", encoding="utf-8").read().strip()
    put(f"🧰️framework/🔨️modules/🖼️assets/🔣️icons/🤖️generated/🖼️icon_svgs/{name}.svg", source)
