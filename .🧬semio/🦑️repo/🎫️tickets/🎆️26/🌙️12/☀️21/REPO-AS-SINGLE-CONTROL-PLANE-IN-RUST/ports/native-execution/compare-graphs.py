#!/usr/bin/env python3
"""⚖️ Compares the sealed TypeScript graph with the native one of the same tree and says per kind of target whether `run` may use the native one.

python3 -I compare-graphs.py <repository> <typescript> <native> <new result folder> [--closures=<folder>,…]

Each side is a sealed generation (the folder with `current.json`, or its assembly `<sha256>.graph`) or the document of `repo graph --graph-policy=current --json`. A sealed side is read row by row and its file lists stay in the file until one is asked for. --closures names folders with closure documents (`<sha256>.json`), by default those of the checkout's graph stores.
A kind stays closed when one of its targets differs in existence, cacheability, outputs, dependencies or definition, or when it is not provable that the native inputs cover all TypeScript inputs. More native inputs and less native caching are safe.
Writes `differences.jsonl` and `evidence.json`; the evidence is what the schema value of the reader is held against.
@see ./compare-graphs.test.py"""
import collections, hashlib, json, re, sys
from functools import lru_cache
from pathlib import Path

VERBS = ("build", "check", "test", "lint", "verify", "generate", "dev", "deps")
SELECTION = "selection"
DEFAULT = ["{projectRoot}/**/*"]
TOKEN = re.compile(r"^SEMIO_SOURCE_CLOSURE_([a-f0-9]{64})$")
WILD = re.compile(r"[?*{\[(]")
FIELDS = ("execution", "configurations", "defaultConfiguration", "continuous", "parallelism")


REFERENCE = "fileList"
PLACE = "{workspaceRoot}/"


def reduced(value):
    """🗃️ A reference to a stored file list without its place, so that both sides name an equal list alike."""
    return {REFERENCE: value[REFERENCE]} if REFERENCE in value else value


def assembly_of(folder):
    """📌️ The assembly the pointer of a generation folder selects."""
    pointer = json.loads((folder / "current.json").read_bytes())
    raw = (folder / "m" / f"{pointer['manifest']}.json").read_bytes()
    if hashlib.sha256(raw).hexdigest() != pointer["manifest"]:
        raise SystemExit(f"{folder}: the manifest differs from its name")
    return folder / "o" / f"{json.loads(raw)['assembly']['sha256']}.graph"


def canonical(value):
    return json.dumps(value, sort_keys=True, ensure_ascii=False)


def kind(name, target):
    """🏷️ The kind of a target: how it is executed and the verb its name starts with."""
    execution = target.get("execution") or {}
    words = (execution.get("nativeOwnerCommand") or {}).get("arguments")
    if isinstance(words, list):
        family = "crate" if words[1:3] == ["native", "cargo"] else "crate-script"
    elif execution.get("ownerArguments") is True:
        family = "wrapped-script"
    else:
        family = execution.get("kind") if isinstance(execution.get("kind"), str) else "unknown"
    verb = name.split("-")[0]
    return f"{family}:{verb if verb in VERBS else 'other'}"


def cached(target):
    """💾️ Whether a target replays, by the rule of the engine's decision."""
    execution, row = target.get("execution") or {}, ((target.get("metadata") or {}).get("semio") or {}).get("cache") or {}
    if target.get("continuous"):
        return False
    if execution.get("kind") == "noop":
        return True
    if row.get("class", "deterministic") != "deterministic" or target.get("cache") is False:
        return False
    return (target.get("cache") is True or row.get("class") == "deterministic") and isinstance(target.get("outputs"), list)


@lru_cache(None)
def matcher(pattern):
    """🎯️ The portable source glob as an expression, or nothing for a form that is not read."""
    def choices(text, mark):
        depth, start, rows = 0, 0, []
        for at, letter in enumerate(text):
            depth += (letter in "({") - (letter in ")}")
            if letter == mark and depth == 0:
                rows.append(text[start:at])
                start = at + 1
        return rows + [text[start:]]

    def closing(text, at, first, last):
        depth = 0
        for index in range(at, len(text)):
            depth += (text[index] == first) - (text[index] == last)
            if depth == 0:
                return index
        raise ValueError(text)

    def read(text):
        at, found = 0, ""
        while at < len(text):
            mark, follows = text[at], text[at + 1:at + 2]
            if follows == "(" and mark in "?+*":
                raise ValueError(text)
            if follows == "(" and mark in "!@":
                end = closing(text, at + 1, "(", ")")
                inner = "|".join(map(read, choices(text[at + 2:end], "|")))
                if mark == "@":
                    found += f"(?:{inner})"
                else:
                    found += f"(?!(?:{inner}){read(text[end + 1:].split('/')[0])}(?:/|$))[^/]*"
                at = end + 1
            elif mark == "{":
                end = closing(text, at, "{", "}")
                found += "(?:" + "|".join(map(read, choices(text[at + 1:end], ","))) + ")"
                at = end + 1
            elif mark == "[":
                end = text.index("]", at)
                body = text[at + 1:end]
                found += "[" + ("^" + body[1:] if body[:1] in "!^" else body).replace("\\", "\\\\") + "]"
                at = end + 1
            elif text.startswith("**/", at):
                found, at = found + "(?:.*/)?", at + 3
            elif text.startswith("**", at):
                found, at = found + ".*", at + 2
            else:
                found, at = found + ("[^/]*" if mark == "*" else "[^/]" if mark == "?" else re.escape(mark)), at + 1
        return found

    try:
        return re.compile(read(pattern), re.S)
    except (ValueError, re.error):
        return None


@lru_cache(None)
def folder(pattern):
    """📁️ The literal folder below which a glob matches, and whether it matches everything there."""
    wild = WILD.search(pattern)
    if not wild:
        return pattern, False
    literal = pattern[:wild.start()]
    literal = literal[:literal.rfind("/") + 1]
    return literal, pattern[len(literal):] in ("**/*", "**")


class Side:
    """🗺️ One graph: its projects, edges and the expansion of its inputs as the engine expands them."""

    def __init__(self, path):
        path, self.lists = Path(path), {}
        path = assembly_of(path) if path.is_dir() else path
        if path.suffix == ".graph":
            document = self.sealed(path)
        else:
            raw = path.read_bytes()
            self.sha256 = hashlib.sha256(raw).hexdigest()
            document = json.loads(raw)
        if not isinstance(document.get("projects"), dict) or not isinstance(document.get("dependencies"), list):
            raise SystemExit(f"{path}: not the document of `repo graph --graph-policy=current --json`")
        self.projects, self.groups = document["projects"], document.get("namedInputs") or {}
        self.table = document.get("nativeClosures") or {}
        self.unavailable = sorted(row["root"] for row in document.get("unavailable") or [])
        self.edges = collections.defaultdict(list)
        for edge in document["dependencies"]:
            if edge["target"] in self.projects and edge["target"] not in self.edges[edge["source"]]:
                self.edges[edge["source"]].append(edge["target"])
        self.closures, self.expanded = {}, (None, {})

    def sealed(self, path):
        """🔏️ The document an assembly spells row by row; of a file list only the place is kept."""
        whole, place, projects, end = hashlib.sha256(), 0, {}, {}
        with open(path, "rb") as rows:
            for line in rows:
                whole.update(line)
                if line.startswith(b'{"kind":"list",'):
                    self.lists[hashlib.sha256(line).hexdigest()] = (path, place, len(line))
                else:
                    row = json.loads(line, object_hook=reduced)
                    if row["kind"] == "member":
                        projects[row["name"]] = {key: row["project"][key] for key in ("root", "tags", "namedInputs", "targets") if key in row["project"]}
                    else:
                        end = row
                place += len(line)
        self.sha256 = whole.hexdigest()
        if self.sha256 != path.stem or not end:
            raise SystemExit(f"{path}: the assembly is cut short or differs from its name")
        return {**end, "projects": projects}

    def target(self, project, name):
        return ((self.projects.get(project) or {}).get("targets") or {}).get(name)

    def closure(self, project):
        if project not in self.closures:
            found, pending = {project: None}, [project]
            for source in pending:
                for name in self.edges.get(source, ()):
                    if name not in found:
                        found[name] = None
                        pending.append(name)
            self.closures[project] = tuple(found)[1:]
        return self.closures[project]

    def owners(self, reference):
        """🪢️ The owners a compact `{closureOf, tests}` list names, by the closure table of the end row."""
        owner = reference["closureOf"]
        row = lambda name, key: (self.table.get(name) or {}).get(key) or []
        found, pending = {owner}, list(row(owner, "tests" if reference.get("tests") is True else "direct"))
        while pending:
            name = pending.pop()
            if name not in found:
                found.add(name)
                pending += row(name, "direct")
        return sorted(found - {owner})

    def group(self, project, name):
        own = (self.projects[project].get("namedInputs") or {}).get(name)
        return own if own is not None else self.groups.get(name, DEFAULT if name == "default" else None)

    def steps(self, project, value):
        """🪜️ One declaration as its leaf row or as the groups and patterns it stands for."""
        if isinstance(value, str):
            if value.startswith("^"):
                name = value[1:]
                literal = name.startswith(("{projectRoot}", "{workspaceRoot}"))
                return None, [(target, name, literal) for target in self.closure(project)]
            if self.group(project, value) is not None:
                return None, [(project, value, False)]
            return self.file(project, value), []
        if not isinstance(value, dict):
            return ("unsupported", canonical(value)), []
        if REFERENCE in value:
            return ("closure", value[REFERENCE]), []
        if isinstance(value.get("env"), str):
            token = TOKEN.match(value["env"])
            return (("closure", token[1]) if token else ("env", value["env"])), []
        if isinstance(value.get("fileset"), str):
            return self.file(project, value["fileset"]), []
        if isinstance(value.get("externalDependencies"), list):
            return ("external", tuple(sorted(map(str, value["externalDependencies"])))), []
        if isinstance(value.get("runtime"), str):
            return ("runtime", value["runtime"]), []
        if "dependentTasksOutputFiles" in value:
            return ("dependency-outputs", canonical(value)), []
        if isinstance(value.get("input"), str):
            owners = value.get("projects", project)
            if value.get("dependencies") is True:
                owners = self.closure(project)
            owners = [owners] if isinstance(owners, str) else self.owners(owners) if isinstance(owners, dict) and owners.get("closureOf") in self.table else owners
            if isinstance(owners, (list, tuple)) and all(isinstance(owner, str) for owner in owners):
                return None, [(owner, value["input"], False) for owner in owners]
        return ("unsupported", canonical(value)), []

    def file(self, project, pattern):
        exclude, text = pattern.startswith("!"), pattern.removeprefix("!")
        root = self.projects[project].get("root", "")
        root = "" if root == "." else root
        first, *rest = text.split("{workspaceRoot}")
        text = first.replace("{projectRoot}", root) + "".join(part.removeprefix("/").replace("{projectRoot}", root) for part in rest)
        return ("exclude" if exclude else "file", text.removeprefix("./").lstrip("/"))

    def expand(self, project, values):
        """🔭️ All leaf rows of a list of declarations; what one declaration of the current project stands for is kept."""
        if self.expanded[0] != project:
            self.expanded = (project, {})
        held, rows = self.expanded[1], set()
        for value in values:
            key = canonical(value)
            if key not in held:
                held[key] = self.leaves(project, value)
            rows |= held[key]
        return rows

    def leaves(self, project, value):
        """🍃️ The leaf rows of one declaration."""
        rows, seen, pending = set(), set(), [(project, value)]
        while pending:
            owner, value = pending.pop()
            row, groups = self.steps(owner, value)
            if row:
                rows.add(row)
            for entry in groups:
                if entry in seen:
                    continue
                seen.add(entry)
                name, group, literal = entry
                found = [group] if literal else self.group(name, group) if name in self.projects else None
                if isinstance(found, list):
                    pending += [(name, value) for value in found]
                else:
                    rows.add(("unsupported", f"unknown group {name}:{group}"))
        return rows

    def needs(self, project, name):
        """🔗️ The dependencies of a target as named tasks; `^` finds the nearest dependency that has the target."""
        found = set()
        for entry in self.target(project, name).get("dependsOn") or []:
            row = {"target": entry} if isinstance(entry, str) else entry
            wanted, extra = row["target"], canonical({key: value for key, value in row.items() if key not in ("target", "projects", "dependencies")})
            owners = row.get("projects", "self")
            above = wanted.startswith("^") or owners == "dependencies" or row.get("dependencies") is True
            wanted = wanted.removeprefix("^")
            if above:
                seen, pending = {project}, list(self.edges.get(project, ()))
                while pending:
                    owner = pending.pop()
                    if owner in seen:
                        continue
                    seen.add(owner)
                    if self.target(owner, wanted) is not None:
                        found.add((f"{owner}:{wanted}", extra))
                    else:
                        pending += self.edges.get(owner, ())
            elif ":" in wanted and owners == "self":
                found.add((wanted, extra))
            else:
                owners = [project] if owners == "self" else [owners] if isinstance(owners, str) else owners
                found |= {(f"{owner}:{wanted}", extra) for owner in owners}
        return found


class Comparison:
    """🆚️ The TypeScript side as the measure, the native side as the subject."""

    def __init__(self, measure, subject, folders):
        self.measure, self.subject, self.folders = measure, subject, folders
        self.relations, self.documents, self.differences = {}, {}, []
        self.holders, self.shares, self.indexed = {}, {}, set()
        self.kinds = collections.defaultdict(collections.Counter)
        self.counts = {row: collections.Counter() for row in ("projects", "targets", "inputs", "cache claims")}

    def files(self, digest):
        """🧾️ The files of a closure document, or nothing when no folder holds it unchanged."""
        if self.documents.get(digest, True) is True:
            self.documents[digest] = None
            stored = self.measure.lists.get(digest) or self.subject.lists.get(digest)
            if stored:
                with open(stored[0], "rb") as rows:
                    rows.seek(stored[1])
                    self.documents[digest] = [path.removeprefix(PLACE) for path in json.loads(rows.read(stored[2]))["files"]]
                return self.documents[digest]
            for place in self.folders:
                path = place / f"{digest}.json"
                if path.is_file() and hashlib.sha256(raw := path.read_bytes()).hexdigest() == digest:
                    self.documents[digest] = json.loads(raw)["files"]
                    break
        return self.documents[digest]

    def holding(self, digests):
        """📇️ The index of the files in the native lists and in these closure documents: which of them name a file."""
        fresh = digests - self.indexed
        if fresh:
            fresh |= self.subject.lists.keys() - self.indexed
            self.shares = {}
        for digest in fresh:
            for path in self.files(digest) or ():
                self.holders.setdefault(path, set()).add(digest)
            self.indexed.add(digest)
            self.documents[digest] = self.documents[digest] and True
        return self.holders

    def unheld(self, digest, closures):
        """🧮️ The files of a TypeScript closure no native closure of the target names; files the same native closures name are asked for together."""
        self.holding(closures)
        if digest not in self.shares:
            shares = collections.defaultdict(list)
            for path in self.files(digest):
                shares[frozenset(self.holders.get(path, ()))].append(path)
            self.shares[digest] = list(shares.items())
        return [path for holders, paths in self.shares[digest] if holders.isdisjoint(closures) for path in paths]

    def relation(self, project, group):
        """🧩️ Whether one group of a project says the same on both sides, natively at least as much, or something else."""
        key = (project, group)
        if key not in self.relations:
            self.relations[key] = "other"
            if project in self.measure.projects and project in self.subject.projects:
                values = [side.group(project, group) for side in (self.measure, self.subject)]
                if all(isinstance(value, list) for value in values):
                    self.relations[key] = self.lists(project, *values)
        return self.relations[key]

    def lists(self, project, left, right):
        """🧮️ The same question for two lists of declarations, answered without expanding equal parts."""
        texts = [set(map(canonical, values)) for values in (left, right)]
        extra = [self.subject.steps(project, json.loads(text)) for text in texts[1] - texts[0]]
        if texts[0] - texts[1] or any(groups or row[0] in ("exclude", "unsupported") for row, groups in extra):
            return "other"
        found = "more" if extra else "same"
        for value in left:
            row, groups = self.measure.steps(project, value)
            other, natives = self.subject.steps(project, value)
            if row != other or set(groups) != set(natives):
                return "other"
            for name, group, literal in set(groups):
                part = "same" if literal else self.relation(name, group)
                if part == "other":
                    return "other"
                found = "more" if part == "more" else found
        return found

    def uncovered(self, project, left, right):
        """🕳️ What the native inputs do not provably cover: pairs of the kind of row and the row."""
        rows, others = self.measure.expand(project, left), self.subject.expand(project, right)
        pick = lambda source, name: {value for label, value in source if label == name}
        missing = [(label, value) for label, value in rows - others if label not in ("file", "exclude", "closure", "external")]
        missing += [row for row in others - rows if row[0] == "unsupported"]
        names = {name for row in pick(others, "external") for name in row}
        missing += [("external", name) for row in pick(rows, "external") for name in row if name not in names]
        closures = pick(others, "closure")
        held = lambda path: not closures.isdisjoint(self.holding(closures).get(path, ()))
        wanted, chosen = pick(rows, "file"), pick(others, "file")
        out, barred = pick(rows, "exclude"), pick(others, "exclude")
        globs, whole = collections.defaultdict(list), set()
        for pattern in filter(WILD.search, chosen):
            place, every = folder(pattern)
            globs[place].append(pattern)
            whole.update([place] if every else [])
        above = lambda path: [path[:at] for at in range(len(path) + 1) if at == 0 or path[at - 1] == "/"]
        def hit(patterns, path, unread):
            return any(pattern == path or path.startswith(folder(pattern)[0]) and WILD.search(pattern) and (found.fullmatch(path) if (found := matcher(pattern)) else unread) for pattern in patterns)
        def chosen_by_pattern(path):
            return (path in chosen or any((found := matcher(pattern)) and found.fullmatch(path) for place in above(path) for pattern in globs.get(place, ()))) and not hit(barred, path, True)
        for digest in pick(rows, "closure") - closures:
            known = self.files(digest) is not None
            missing += [("file", path) for path in self.unheld(digest, closures) if not chosen_by_pattern(path)] if known else [("closure without its document", digest)]
        for pattern in wanted - chosen:
            if WILD.search(pattern):
                missing += [] if any(place in whole for place in above(folder(pattern)[0])) else [("glob", pattern)]
            elif not hit(out, pattern, False) and not held(pattern) and not chosen_by_pattern(pattern):
                missing.append(("file", pattern))
        spared = [folder(pattern)[0] for pattern in out if folder(pattern)[1]]
        for pattern in barred - out:
            place = folder(pattern)[0]
            if any(place.startswith(other) for other in spared):
                continue
            for value in wanted:
                if not WILD.search(value):
                    if hit([pattern], value, True) and not hit(out, value, False) and not held(value):
                        missing.append(("native exclusion", pattern))
                        break
                elif place.startswith(folder(value)[0]) or folder(value)[0].startswith(place):
                    missing.append(("native exclusion", pattern))
                    break
        return sorted(set(missing))

    def rules(self, project, left, right):
        """🏭️ The names of the declarations that differ, as the rule of the producer that wrote them."""
        texts = [set(map(canonical, values)) for values in (left, right)]
        names = set()
        for value in left:
            for name, group, literal in self.measure.steps(project, value)[1]:
                if not literal and self.relation(name, group) == "other":
                    names.add(re.sub(r"\d+$", "", group))
        return ", ".join(sorted(names)) or ("own list" if texts[0] != texts[1] else "dependencies of the project")

    def note(self, label, task, reason, rule, detail, closes=True):
        self.differences.append({"kind": label, "task": task, "reason": reason, "rule": rule, "closes": closes, "detail": detail})

    def compare(self, project, name, left, right):
        """🎯️ One target of both sides: what it counts as for its kind."""
        task, label, before = f"{project}:{name}", kind(name, right), len(self.differences)
        note = lambda *row, **more: self.note(label, task, *row, **more)
        if kind(name, left) != label:
            note("kind", "execution", f"TypeScript: {kind(name, left)}")
            self.kinds[kind(name, left)].update(targets=1, closed=1)
            self.note(kind(name, left), task, "kind", "execution", f"native: {label}")
        rows = [cached(target) for target in (left, right)]
        rule = lambda target: canonical(((target.get("metadata") or {}).get("semio") or {}).get("cache"))
        if rows[1] and not rows[0]:
            note("more cacheable", "cache policy", f"TypeScript {rule(left)}, native {rule(right)}")
        elif rows[0] and not rows[1]:
            note("less cacheable", "cache policy", f"TypeScript {rule(left)}, native {rule(right)}", closes=False)
        self.counts["cache claims"]["same" if rows[0] == rows[1] else "native less" if rows[0] else "native more"] += 1
        outputs = [sorted(map(canonical, target.get("outputs") or [])) for target in (left, right)]
        if outputs[0] != outputs[1]:
            note("outputs", "outputs", {"typescript": left.get("outputs"), "native": right.get("outputs")})
        if canonical(left.get("dependsOn") or []) != canonical(right.get("dependsOn") or []) or project in self.moved:
            needs = [side.needs(project, name) for side in (self.measure, self.subject)]
            if needs[0] != needs[1]:
                note("dependencies", "dependsOn", {"missing": sorted(needs[0] - needs[1])[:20], "extra": sorted(needs[1] - needs[0])[:20]})
        semio = [{**((target.get("metadata") or {}).get("semio") or {}), "cache": None} for target in (left, right)]
        for field in FIELDS:
            if canonical(left.get(field)) != canonical(right.get(field)):
                note("definition", field, {"typescript": left.get(field), "native": right.get(field)})
        for field in sorted(set(semio[0]) | set(semio[1])):
            if canonical(semio[0].get(field)) != canonical(semio[1].get(field)):
                note("definition", f"metadata.{field}", {"typescript": semio[0].get(field), "native": semio[1].get(field)})
        inputs = [target.get("inputs") if target.get("inputs") is not None else DEFAULT for target in (left, right)]
        found = self.lists(project, *inputs)
        if found == "other":
            missing = self.uncovered(project, *inputs)
            found = "more"
            if missing:
                note("fewer inputs", self.rules(project, *inputs), {"count": len(missing), "first": missing[:20]})
        mine = self.differences[before:]
        self.counts["inputs"]["same" if found == "same" else "native less" if any(row["reason"] == "fewer inputs" for row in mine) else "native more"] += 1
        closed = any(row["closes"] and row["kind"] == label for row in mine)
        self.kinds[label].update(targets=1, closed=int(closed), moreInputs=int(not closed and found == "more"), lessCached=int(not closed and bool(mine)))

    def all(self):
        left, right = self.measure, self.subject
        self.moved = {name for name in set(left.projects) | set(right.projects) if set(left.edges.get(name, ())) != set(right.edges.get(name, ()))}
        moved, pending = set(self.moved), list(self.moved)
        above = collections.defaultdict(set)
        for side in (left, right):
            for source, targets in side.edges.items():
                for target in targets:
                    above[target].add(source)
        while pending:
            for source in above[pending.pop()] - moved:
                moved.add(source)
                pending.append(source)
        self.moved = moved
        for root in sorted(set(left.unavailable) ^ set(right.unavailable)):
            self.note(SELECTION, root, "withheld project", "catalogue", "on one side only")
        for project in sorted(set(left.projects) | set(right.projects)):
            before = len(self.differences)
            sides = [side.projects.get(project) for side in (left, right)]
            targets = [(side or {}).get("targets") or {} for side in sides]
            self.counts["projects"]["native less" if sides[1] is None else "native more" if sides[0] is None else "same"] += 1
            self.counts["targets"].update({"same": len(targets[0].keys() & targets[1].keys()), "native less": len(targets[0].keys() - targets[1].keys()), "native more": len(targets[1].keys() - targets[0].keys())})
            if None in sides:
                self.note(SELECTION, project, "project", "catalogue", "missing natively" if sides[1] is None else "native only")
            else:
                for field in ("root", "tags"):
                    if canonical(sides[0].get(field)) != canonical(sides[1].get(field)):
                        self.note(SELECTION, project, "project", field, [side.get(field) for side in sides])
                edges = [set(side.edges.get(project, ())) for side in (left, right)]
                if edges[0] != edges[1]:
                    self.note(SELECTION, project, "edges", "project dependencies", {"missing": sorted(edges[0] - edges[1])[:20], "extra": sorted(edges[1] - edges[0])[:20]})
            for name in sorted(set(targets[0]) | set(targets[1])):
                if name in targets[0] and name in targets[1]:
                    self.compare(project, name, targets[0][name], targets[1][name])
                    continue
                label, said = kind(name, targets[0].get(name) or targets[1][name]), "missing natively" if name in targets[0] else "native only"
                self.kinds[label].update(targets=1, closed=1)
                self.note(label, f"{project}:{name}", "target", "catalogue", said)
                self.note(SELECTION, f"{project}:{name}", "target", "catalogue", said)
            self.kinds[SELECTION].update(targets=1, closed=int(any(row["kind"] == SELECTION for row in self.differences[before:])))
        if any(row["reason"] == "withheld project" for row in self.differences):
            self.kinds[SELECTION].update(closed=1)
        return self


def main(words):
    flags = dict((word[2:].split("=", 1) + [""])[:2] for word in words if word.startswith("--"))
    paths = [Path(word).resolve() for word in words if not word.startswith("--")]
    if len(paths) != 4 or set(flags) - {"closures"}:
        raise SystemExit(__doc__)
    root, typescript, native, results = paths
    if results.exists():
        raise SystemExit("the result folder must be new")
    stores = [root / ".cache/b/g", root / ".cache/b/g/native"]
    folders = [Path(name) for name in flags["closures"].split(",")] if flags.get("closures") else [store / "build-input-closures" for store in stores]
    schema = root / "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🏭️native-producer/🧬️schema/🔣️.json"
    producer = json.loads(schema.read_text("utf-8"))["definitions"]["ProducerIdentity"]["const"]
    work = Comparison(Side(typescript), Side(native), folders).all()
    rows = {name: {field: count[field] for field in ("targets", "moreInputs", "lessCached", "closed")} for name, count in sorted(work.kinds.items())}
    results.mkdir(parents=True)
    with open(results / "differences.jsonl", "w", encoding="utf-8") as file:
        file.writelines(json.dumps(row, ensure_ascii=False) + "\n" for row in work.differences)
    evidence = {"version": 1, "producer": producer, "typescript": work.measure.sha256, "native": work.subject.sha256, "kinds": rows, "counts": work.counts}
    (results / "evidence.json").write_text(json.dumps(evidence, ensure_ascii=False, indent=2) + "\n", "utf-8")
    print("# Native graph against the TypeScript graph\n\n| | same | native more | native less or not provable |\n| --- | --- | --- | --- |")
    for name, row in work.counts.items():
        print(f"| {name} | {row['same']} | {row['native more']} | {row['native less']} |")
    print("\n| Kind | targets | more inputs, safe | less cached, safe | closed by | may open |\n| --- | --- | --- | --- | --- | --- |")
    for name, row in rows.items():
        print(f"| {name} | {row['targets']} | {row['moreInputs']} | {row['lessCached']} | {row['closed']} | {'no' if row['closed'] else 'yes'} |")
    print("\n| Kind | difference | rule | targets | closes | example |\n| --- | --- | --- | --- | --- | --- |")
    grouped = collections.defaultdict(list)
    for row in work.differences:
        grouped[row["kind"], row["reason"], row["rule"], row["closes"]].append(row["task"])
    for (name, reason, rule, closes), tasks in sorted(grouped.items(), key=lambda row: (row[0][0], -len(row[1]), row[0][1:3])):
        print(f"| {name} | {reason} | {rule} | {len(tasks)} | {'yes' if closes else 'no'} | {tasks[0]} |")
    lost = sorted(digest for digest, files in work.documents.items() if files is None)
    print(f"\nClosure documents not found: {len(lost)}. A kind that needs one stays closed." if lost else "\nEvery closure document asked for was found.")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
