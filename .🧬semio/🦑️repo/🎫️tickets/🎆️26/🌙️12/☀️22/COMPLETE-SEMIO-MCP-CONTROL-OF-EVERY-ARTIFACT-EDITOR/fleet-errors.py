"""🩺️ Errors of carried checks by crate, with the plugin components each one stops: python3 fleet-errors.py <source folder> <package,…> <cargo.log …>

FLEET_TABLE=<file> also writes one line per package: package, worker, exit, errors, first error; FLEET_WORKER names the worker of each log in order."""
import collections, json, os, re, sys

source, packages, logs = sys.argv[1], sys.argv[2].split(","), sys.argv[3:]
edges = {}
for name in ("🌎️hub/Cargo.lock",):
    for block in open(f"{source}/{name}", encoding="utf8").read().split("[[package]]")[1:]:
        found = re.search(r"dependencies = \[(.*?)\]", block, re.S)
        edges.setdefault(re.search(r'name = "(.*?)"', block)[1], set()).update(line.split()[0] for line in re.findall(r'"(.*?)"', found[1]) if line) if found else None


def closure(package):
    seen, stack = {package}, [package]
    while stack:
        for name in edges.get(stack.pop(), ()):
            if name not in seen:
                seen.add(name)
                stack.append(name)
    return seen


reach = {package: closure(package) for package in packages}
errors, failed, passed, worker, own = collections.OrderedDict(), {}, set(), {}, {}
names = os.environ.get("FLEET_WORKER", "").split() + ["-"] * len(logs)
for index, log in enumerate(logs):
    text = open(log, encoding="utf8", errors="replace").read()
    for match in re.finditer(r"could not compile `([^`]+)`", text):
        failed[match[1]] = []
        worker.setdefault(match[1], names[index])
        before = text[: match.start()]
        found = re.findall(r"^(error(?:\[E\d+\])?: (?!could not compile).*)\n(?:.*\n){0,3}? *--> (.*)$", before[max(0, len(before) - 400000):], re.M)
        count = re.search(r"due to (\d+) previous error", text[match.start() : match.start() + 300])
        own.setdefault(match[1], (int(count[1]) if count else 1, found))
    for line in text.splitlines():
        if line.startswith('{"reason":"compiler-artifact"'):
            name = json.loads(line)["target"]["name"].replace("_", "-")
            if name in reach:
                passed.add(name)
                worker[name] = names[index]
    for match in re.finditer(r"^(error(?:\[E\d+\])?: (?!could not compile).*)\n(?:.*\n){0,3}? *--> (.*)$", text, re.M):
        errors.setdefault((match[2], match[1]), None)
print(f"{len(passed)} of {len(packages)} components checked green: {' '.join(sorted(name.replace('semio-hub-', '').replace('-component', '') for name in passed))}\n")
for crate in failed:
    hit = [name.replace("semio-hub-", "").replace("-component", "") for name in packages if crate in reach[name]]
    print(f"{crate} stops {len(hit)}: {' '.join(hit)}")
print()
for place, message in errors:
    print(place.split("🔨️modules/", 1)[-1][-150:], "|", message[:230])

if os.environ.get("FLEET_TABLE"):
    with open(os.environ["FLEET_TABLE"], "w", encoding="utf8") as table:
        table.write("package\tworker\texit\terrors\tfirst error\n")
        for name in packages:
            hit = [] if name in passed else [crate for crate in failed if crate in reach[name]]
            first = " ".join(f"{crate} ({own[crate][0]})" for crate in hit) or "-"
            table.write(f"{name}\t{worker.get(name) or (worker[hit[0]] if hit else '-')}\t{0 if name in passed else 101}\t{sum(own[crate][0] for crate in hit)}\t{first}\n")
