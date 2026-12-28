"""🫙️ An independent model of the neutral compiler directory: reads the vectors, prints one JSON row per frame and per dependency file."""
import json
import posixpath
import re
import sys

vectors = json.load(open(sys.argv[1], encoding="utf-8"))
existing = set(vectors["existing"])


def absolute(base, path):
    return path if path == "" or path.startswith("/") else posixpath.normpath(posixpath.join(base, path))


def emitted(base, value):
    return ",".join(kind if "=" not in kind else kind.split("=", 1)[0] + "=" + absolute(base, kind.split("=", 1)[1]) for kind in value.split(","))


def codegen(base, value):
    name, equals, path = value.partition("=")
    if equals and name in ("incremental", "profile-use", "profile-generate"):
        return name + "=" + absolute(base, path)
    if equals and name == "link-arg":
        return name + "=" + ",".join(absolute(base, part) if absolute(base, part) in existing else part for part in path.split(","))
    return value


def option(base, flag, value):
    if flag == "--extern":
        name, equals, path = value.partition("=")
        return name + equals + absolute(base, path)
    if flag == "-L":
        kind, equals, path = value.partition("=")
        return kind + "=" + absolute(base, path) if equals else absolute(base, value)
    if flag == "--emit":
        return emitted(base, value)
    return absolute(base, value)


def frame(row):
    base, source, args = row["cwd"], row["source"], row["args"]
    specs = [args[at + 1] if text == "--remap-path-prefix" else text.split("=", 1)[1] for at, text in enumerate(args) if text.startswith("--remap-path-prefix")]
    names = [spec.rsplit("=", 1)[1] for spec in specs if spec.rsplit("=", 1)[0] == base]
    if source == "" or not names or names[-1].startswith("/"):
        return None
    result, at = [], 0
    while at < len(args):
        text = args[at]
        if text.startswith("--remap-path-prefix"):
            step = 2 if text == "--remap-path-prefix" else 1
            result += args[at:at + step]
            at += step
            continue
        if text == source:
            result.append(absolute(base, source))
        elif text in ("--out-dir", "-L", "--extern", "--emit"):
            result += [text, option(base, text, args[at + 1])]
            at += 1
        elif text == "-C":
            result += [text, codegen(base, args[at + 1])]
            at += 1
        elif re.match(r"--(out-dir|extern|emit)=", text):
            flag, value = text.split("=", 1)
            result.append(flag + "=" + option(base, flag, value))
        elif text.startswith("-L"):
            result.append("-L" + option(base, "-L", text[2:]))
        elif text.startswith("-C"):
            result.append("-C" + codegen(base, text[2:]))
        else:
            result.append(text)
        at += 1
    return result + ["--remap-path-prefix=" + vectors["directory"] + "=" + names[-1]]


def dependencies(row):
    prefix, output = row["frame"].replace(" ", "\\ ") + "/", row["output"].replace(" ", "\\ ") + "/"
    tokens = re.split(r"((?<!\\)[ \n])", row["text"])
    return "".join(token[len(prefix):] if token.startswith(prefix) and not token.startswith(output) else token for token in tokens)


for row in vectors["frames"]:
    print(json.dumps({"label": row["label"], "value": frame(row)}))
for row in vectors["dependencyFiles"]:
    print(json.dumps({"label": row["label"], "value": dependencies(row)}))
