"""🤝️ Brings back argument declarations of final-src that live-next lost: for each listed verb the one-line
`.action_args` / `.command_args` statements holding the lost ids, replacing a poorer statement of the same kind or
standing before the verb's `.action_interactive_job`. python3 port-args.py <final-src> <live-next> [--check]"""
import pathlib, re, sys

final, target = pathlib.Path(sys.argv[1]), pathlib.Path(sys.argv[2])
check = "--check" in sys.argv
P = "✏️s/🔌️plugins"
VERBS = {
    "📐️cad": ["addObject", "patchObject", "patchSelection", "patchCadPlayReference", "setProjection", "setSunAzimuth", "setSunElevation", "setSunIntensity", "toggleSun"],
    "🗒️note": ["nudgeSelection"],
    "📸️remodel": ["editCalibration", "importFramePayload", "importVideoBytesPayload", "importVideoFramePayload"],
    "💠️lowpoly": ["setActiveObject", "setActivePaintLayer"],
    "🔱️trinity": ["setParameter", "setLodMode"],
}


def ids(line):
    found = {key.split(".")[0] for key in re.findall(r'ActionArgDef::shared\(\s*"([\w.]+)"', line)}
    return found | set(re.findall(r'ActionArgDef::(?!shared)\w+\(\s*"(\w+)"', line))


def balanced(line):
    bare = re.sub(r'"(?:[^"\\]|\\.)*"', '""', line)
    return bare.count("(") == bare.count(")") and bare.count("[") == bare.count("]")


report = []
for plugin, verbs in VERBS.items():
    files = [path for path in (final / P / plugin).rglob("🦀️.rs") if "🧪️" not in str(path) and "node_modules" not in str(path)]
    for verb in verbs:
        done = False
        for path in files:
            other = target / path.relative_to(final)
            if not other.exists():
                continue
            lines = path.read_text().split("\n")
            statements = [line for line in lines if re.match(r'\s*\.(action|command)_args\(\s*"%s"\s*,' % verb, line)]
            if not statements:
                continue
            body = other.read_text().split("\n")
            held = set().union(*[ids(line) for line in body if re.match(r'\s*\.(action|command)_args\(\s*"%s"\s*,' % verb, line)]) if body else set()
            for statement in statements:
                if ids(statement) <= held:
                    continue
                if not balanced(statement):
                    report.append(f"{plugin} {verb}: not one line, left")
                    continue
                method = re.match(r'\s*\.(action|command)_args', statement)[1]
                same = [at for at, line in enumerate(body) if re.match(r'\s*\.%s_args\(\s*"%s"\s*,' % (method, verb), line) and balanced(line) and ids(line) <= ids(statement)]
                anchors = [at for at, line in enumerate(body) if re.match(r'\s*\.action_interactive_job\(\s*"%s"' % verb, line)]
                if same:
                    body[same[0]] = statement
                elif anchors:
                    body.insert(anchors[0], statement)
                else:
                    report.append(f"{plugin} {verb}: no place, left")
                    continue
                held |= ids(statement)
                done = True
                report.append(f"{plugin} {verb}: + {sorted(ids(statement))}")
            if done and not check:
                other.write_text("\n".join(body))
print("\n".join(report))
