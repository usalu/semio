"""🧭 Read-only generator: editor-roster.json and audit-roster.md from the catalog descriptors (🔣️.json) and the published component models in .cache."""
import collections
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, *([os.pardir] * 7)))
CATALOG = os.path.join(ROOT, "✏️s", "🧑‍💻dev", "🧩️catalog", "🤖️generated")
MODELS = os.path.join(ROOT, ".cache", "b", "p", "m", "browser")
SKIP = {".cache", "node_modules", "target", ".git"}
TEST_MARKERS = ("🧪️", "🧫️")


def en(value):
    if isinstance(value, dict):
        return (value.get("reuse") or value.get("native") or {}).get("en")
    return None


def rel(path):
    return os.path.relpath(path, ROOT)


def derive(kind, in_palette):
    if kind == "interaction":
        return "input"
    if kind == "view" and not in_palette:
        return "chrome"
    return "agent"


def audience(item):
    declared = (item.get("semantics") or {}).get("audience")
    return declared or derive(item["kind"], item["inPalette"])


def walk_files(suffixes):
    found = []
    for dirpath, dirnames, filenames in os.walk(ROOT):
        dirnames[:] = [d for d in dirnames if d not in SKIP]
        for name in filenames:
            if name.endswith(suffixes):
                found.append(os.path.join(dirpath, name))
    return found


def load_catalog():
    plugins = json.load(open(os.path.join(CATALOG, "🔌️plugins.json"), encoding="utf-8"))
    catalog = json.load(open(os.path.join(CATALOG, "🦀️catalog.json"), encoding="utf-8"))["plugins"]
    crate = {row["pluginId"]: row["cratePath"] for row in catalog}
    return {p["pluginId"]: dict(p, cratePath=crate.get(p["pluginId"], p["cratePath"])) for p in plugins}


def load_descriptors(plugins):
    by_plugin = collections.defaultdict(list)
    for path in walk_files(("🔣️.json",)):
        if not os.path.isfile(os.path.join(os.path.dirname(path), "🛂️.descriptor.semio")):
            continue
        dirname = rel(os.path.dirname(path))
        if any(marker in dirname for marker in TEST_MARKERS):
            continue
        data = json.load(open(path, encoding="utf-8"))
        pid = data["manifest"]["pluginId"]
        if pid not in plugins:
            continue
        if not plugins[pid]["cratePath"].startswith(dirname + os.sep) and not plugins[pid]["cratePath"].startswith(dirname + "/"):
            continue
        by_plugin[pid].append((rel(path), data))
    return by_plugin


def load_models():
    published = collections.defaultdict(list)
    if not os.path.isdir(MODELS):
        return published
    for mode in sorted(os.listdir(MODELS)):
        base = os.path.join(MODELS, mode, "component-models")
        if not os.path.isdir(base):
            continue
        for key in sorted(os.listdir(base)):
            keydir = os.path.join(base, key)
            if not os.path.isdir(keydir):
                continue
            head = os.path.join(keydir, "head.json")
            current = json.load(open(head))["generation"] if os.path.isfile(head) else None
            for gen in sorted(os.listdir(keydir)):
                gendir = os.path.join(keydir, gen)
                if not os.path.isdir(gendir):
                    continue
                files = os.listdir(gendir)
                wasm = [f for f in files if f.endswith("component.wasm")]
                manifest = [f for f in files if f.endswith("🔣️.json")]
                if not wasm or not manifest:
                    continue
                pid = json.load(open(os.path.join(gendir, manifest[0]), encoding="utf-8"))["manifest"]["pluginId"]
                published[pid].append({"mode": mode, "key": key, "generation": gen, "current": gen == current, "path": rel(gendir)})
    return published


def build_roster(plugins, descriptors, models):
    kinds = {}
    orphan_kinds = []
    plugin_rows = []
    for pid in sorted(plugins):
        plugin = plugins[pid]
        entries = descriptors.get(pid, [])
        plugin_rows.append({
            "pluginId": pid,
            "role": plugin["role"],
            "packageName": plugin["packageName"],
            "cratePath": plugin["cratePath"],
            "descriptor": entries[0][0] if entries else None,
            "modelTarget": f'{plugin["packageName"]}:component:prototype',
            "publishedModels": models.get(pid, []),
            "hasModel": any(m["current"] for m in models.get(pid, [])),
        })
        for path, data in entries:
            manifest = data["manifest"]
            examples = collections.Counter(e["dialect"]["artifactKind"] for e in manifest.get("examples", []))
            for app in manifest["apps"]:
                declared = {k["id"] for k in app.get("artifactKinds", [])}
                if app["role"] != "editor":
                    orphan_kinds.extend((pid, kind) for kind in declared)
                    continue
                kind = app["dialect"]["artifactKind"]
                entry = kinds.setdefault(kind, {
                    "artifactKind": kind,
                    "label": en(next((k.get("label") for k in app.get("artifactKinds", []) if k["id"] == kind), None)) or kind,
                    "owningPlugin": pid,
                    "editorAppIds": [],
                    "windowKindIds": [],
                    "modes": [],
                    "actions": {"total": 0, "agent": 0, "excluded": {"input": 0, "chrome": 0}, "argsWithoutSchema": 0, "noInputDeclared": 0, "ids": []},
                    "commands": {"total": 0, "agent": 0, "excluded": {"input": 0, "chrome": 0}},
                    "examples": 0,
                    "descriptor": path,
                })
                entry["editorAppIds"].append(app["id"])
                entry["windowKindIds"] += [w["id"] for w in app.get("windowKinds", [])]
                entry["modes"] += [m["id"] for m in app.get("modes", [])]
                entry["examples"] += examples.get(kind, 0)
                for action in app.get("actions", []):
                    a = entry["actions"]
                    a["total"] += 1
                    a["ids"].append(action["id"])
                    who = audience(action)
                    if who == "agent":
                        a["agent"] += 1
                    else:
                        a["excluded"][who] += 1
                    a["argsWithoutSchema"] += sum(1 for g in action.get("args", []) if not g.get("schema"))
                    if not action.get("args"):
                        a["noInputDeclared"] += 1
                for command in app.get("commands", []):
                    c = entry["commands"]
                    c["total"] += 1
                    who = audience(command)
                    if who == "agent":
                        c["agent"] += 1
                    else:
                        c["excluded"][who] += 1
    for kind in kinds.values():
        kind["editorAppIds"] = sorted(set(kind["editorAppIds"]))
        kind["windowKindIds"] = sorted(set(kind["windowKindIds"]))
        kind["modes"] = sorted(set(kind["modes"]))
        kind["modelPublished"] = any(m["current"] for m in models.get(kind["owningPlugin"], []))
        kind["actionsWithoutExamples"] = kind["actions"]["total"] if kind["examples"] == 0 else 0
    return sorted(kinds.values(), key=lambda k: k["artifactKind"]), plugin_rows, sorted(set(orphan_kinds))


def main(out_dir):
    plugins = load_catalog()
    descriptors = load_descriptors(plugins)
    models = load_models()
    kinds, plugin_rows, orphan = build_roster(plugins, descriptors, models)
    summary = {
        "catalogPlugins": len(plugins),
        "pluginsWithDescriptor": sum(1 for r in plugin_rows if r["descriptor"]),
        "pluginsWithModel": sum(1 for r in plugin_rows if r["hasModel"]),
        "pluginsWithoutModel": sum(1 for r in plugin_rows if not r["hasModel"]),
        "editorArtifactKinds": len(kinds),
        "editorKindsWithoutExamples": sum(1 for k in kinds if k["examples"] == 0),
        "actionsTotal": sum(k["actions"]["total"] for k in kinds),
        "actionsAgentVisible": sum(k["actions"]["agent"] for k in kinds),
        "actionsExcludedInput": sum(k["actions"]["excluded"]["input"] for k in kinds),
        "actionsExcludedChrome": sum(k["actions"]["excluded"]["chrome"] for k in kinds),
        "commandsTotal": sum(k["commands"]["total"] for k in kinds),
        "commandsAgentVisible": sum(k["commands"]["agent"] for k in kinds),
        "argsWithoutSchema": sum(k["actions"]["argsWithoutSchema"] for k in kinds),
        "nonEditorArtifactKindsWithoutEditor": len(orphan),
    }
    json.dump({"summary": summary, "artifactKinds": kinds, "plugins": plugin_rows, "nonEditorArtifactKinds": [{"owningPlugin": p, "artifactKind": k} for p, k in orphan]},
              open(os.path.join(out_dir, "editor-roster.json"), "w", encoding="utf-8"), ensure_ascii=False, indent=2)
    write_md(out_dir, summary, kinds, plugin_rows)
    print(json.dumps(summary, ensure_ascii=False, indent=2))


def write_md(out_dir, s, kinds, plugin_rows):
    lines = ["# 🧭 Editor roster audit", "",
             "Read-only snapshot generated by `🧭️generate-editor-roster.py` from `✏️s/🧑‍💻dev/🧩️catalog/🤖️generated` (plugin list) and the per-plugin `🔣️.json` descriptors, plus published models under `.cache/b/p/m/browser`. Machine-readable: `editor-roster.json`.", "",
             "## Counts", ""]
    lines += [f"- {k}: {v}" for k, v in s.items()]
    lines += ["", "## Artifact kinds with editors", "",
              "| artifact kind | owning plugin | editor apps | modes | windows | actions (agent / input / chrome) | commands (agent / excluded) | examples | args w/o schema | model |",
              "|---|---|---|---|---|---|---|---|---|---|"]
    for k in kinds:
        a, c = k["actions"], k["commands"]
        lines.append(f"| `{k['artifactKind']}` | {k['owningPlugin']} | {', '.join(f'`{x}`' for x in k['editorAppIds'])} | {', '.join(k['modes'])} | {', '.join(k['windowKindIds'])} | {a['total']} ({a['agent']} / {a['excluded']['input']} / {a['excluded']['chrome']}) | {c['total']} ({c['agent']} / {c['excluded']['input'] + c['excluded']['chrome']}) | {k['examples']} | {a['argsWithoutSchema']} | {'yes' if k['modelPublished'] else 'no'} |")
    lines += ["", "## Kinds without examples or input schemas", ""]
    no_ex = [k["artifactKind"] for k in kinds if k["examples"] == 0]
    no_schema = [k["artifactKind"] for k in kinds if k["actions"]["argsWithoutSchema"] > 0]
    lines += [f"- without examples: {len(no_ex)} — " + (", ".join(f"`{x}`" for x in no_ex) or "none"), f"- with args lacking a schema: {len(no_schema)} — " + (", ".join(f"`{x}`" for x in no_schema) or "none")]
    lines += ["", "## Plugins with a published model (current generation)", ""]
    have = [r for r in plugin_rows if r["hasModel"]]
    lines += [f"- {r['pluginId']} → `{r['modelTarget']}`" for r in have] or ["- none"]
    lines += ["", "## Plugins without a published model", ""]
    miss = [r for r in plugin_rows if not r["hasModel"]]
    lines += [f"- {r['pluginId']} (`{r['packageName']}`)" for r in miss]
    lines += ["", "## Build a model", "",
              "The launcher builds a missing model on demand (`buildMcpComponentModelV1`, `repo run <package>:component:prototype --output=stream`). To build one by hand from the repository root: `repo run <packageName>:component:prototype --output=stream`, e.g. `repo run semio-hub-note-component:component:prototype --output=stream`. Build everything: no single existing target covers all 75 (see `all-model-publication-audit.md` in the prior ticket).", "",
              "## Not checked", "",
              "- No build, no `repo` command, no `repo show_targets`, no git command was run; no MCP server was started or queried.",
              "- Descriptors are the committed JSON (`🔣️.json`) only; the binary `🛂️.descriptor.semio` and the wasm sources were not decoded or compared.",
              "- Action `kind`/`inPalette` audience is derived with the Rust rule in `🎯️audience-and-execution/🦀️.rs`; the MCP runtime may resolve it differently if capability filters apply later.",
              "- Existence of examples is by plugin-level `manifest.examples` matched on `dialect.artifactKind`; example validity (schema check, rendering) was not tested.",
              "- Model presence is by files on this machine only; remote/offline caches were not inspected.",
              "- Per-model build cost and duration were not measured."]
    open(os.path.join(out_dir, "audit-roster.md"), "w", encoding="utf-8").write("\n".join(lines) + "\n")


if __name__ == "__main__":
    main(HERE if len(sys.argv) < 2 else sys.argv[1])
