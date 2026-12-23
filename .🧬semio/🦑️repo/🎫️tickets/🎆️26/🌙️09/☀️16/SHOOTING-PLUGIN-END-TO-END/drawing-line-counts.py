"""📏️ Counts the stroked segments and their length per line section of the drawings in a folder."""
import math, pathlib, re, sys

for path in sorted(pathlib.Path(sys.argv[1]).glob("*.svg")):
    markup = path.read_text()
    totals = []
    for section in ("hidden-lines", "visible-lines", "outline-lines"):
        found = re.search(r'<g id="%s".*?(?=<g id="(?:background|fills|hidden-lines|visible-lines|outline-lines)"|</svg>)' % section, markup, re.S)
        segments, length = 0, 0.0
        for data in re.findall(r' d="([^"]*)"', found.group(0) if found else ""):
            point = start = None
            for command, body in re.findall(r"([MLQZ])([^MLQZ]*)", data):
                values = [float(value) for value in re.findall(r"-?\d*\.?\d+(?:e-?\d+)?", body)]
                if command == "M":
                    point = start = tuple(values[:2])
                    values, command = values[2:], "L"
                for target in ([start] if command == "Z" else [tuple(values[at:at + 2]) for at in range(0, len(values) - 1, 2)]):
                    segments += 1
                    length += math.dist(point, target)
                    point = target
        totals.append(f"{section} {segments} segments {length:.0f} px")
    print(path.name, len(markup) // 1024, "KiB |", " | ".join(totals))
