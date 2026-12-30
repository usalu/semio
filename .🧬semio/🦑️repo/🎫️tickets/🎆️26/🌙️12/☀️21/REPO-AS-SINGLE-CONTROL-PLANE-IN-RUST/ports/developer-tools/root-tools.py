# 🧹️ Root dashboard tools (📋️project.json): drops the Bun-only duplicate of `cargo`, pins the inspector to what is installed, and labels what starts Bun.
# Run from the repository root during turn 12: python3 -I <this file> [--check] [--table <file>].
import json, pathlib, re, sys

L = lambda en, de: {"en": en, "de": de}
BUN = L(" Starts Bun.", " Startet Bun.")
MAY = L(" Starts Bun and may first install missing dependencies from the configured package registries.", " Startet Bun und installiert gegebenenfalls zuerst fehlende Abhängigkeiten aus den eingerichteten Paketquellen.")
DUPLICATES = {"native-cargo": "cargo"}
LABELS = {
    "build-graph": BUN, "build-projects": BUN, "build-targets": BUN, "build-project": BUN, "build-cache-clear": BUN,
    "build-remote-cache-serve": BUN, "build-remote-cache-gc": BUN, "build-remote-execution-serve": BUN, "run-script": BUN,
    "bun-test": BUN, "build-tools": BUN, "build-deps-sync": BUN, "build-deps-lock": BUN,
    "verify-build-parity": MAY, "storybook-static": MAY, "os-mcp-stdio": BUN, "mcp-inspector-os": BUN,
    "gemini": L(" Starts the Gemini CLI with every approval switched off.", " Startet die Gemini-CLI mit abgeschalteten Rückfragen."),
    "kiro": L(" Starts the Kiro CLI trusting every tool without asking.", " Startet die Kiro-CLI, die jedem Werkzeug ohne Rückfrage vertraut."),
}
NEW_TEXT = {
    "storybook-static": (L("Serve the built Storybook", "Gebautes Storybook bereitstellen"), L("Build and serve the static Storybook on a local port.", "Das statische Storybook bauen und auf einem lokalen Port bereitstellen.")),
    "os-mcp-stdio": (L("Serve the workspace MCP server over stdio", "Workspace-MCP-Server über stdio bereitstellen"), L("The server agents use for workspace artifacts.", "Der Server, den Agenten für Workspace-Artefakte nutzen.")),
    "mcp-inspector-os": (L("Inspect the workspace MCP server", "Workspace-MCP-Server untersuchen"), L("Runs the MCP Inspector 2.19.0 only when it is already installed; a person installs it with `bun add --global @modelcontextprotocol/inspector@2.19.0` from the npm registry.", "Startet den MCP Inspector 2.19.0 nur, wenn er schon installiert ist; eine Person installiert ihn mit `bun add --global @modelcontextprotocol/inspector@2.19.0` aus der npm-Registry.")),
    "gemini": (L("Start the Gemini agent", "Gemini-Agenten starten"), L("Needs an installed Gemini CLI.", "Benötigt eine installierte Gemini-CLI.")),
    "kiro": (L("Start the Kiro agent", "Kiro-Agenten starten"), L("Needs an installed Kiro CLI.", "Benötigt eine installierte Kiro-CLI.")),
}

path = pathlib.Path("📋️project.json")
raw = path.read_text(encoding="utf-8")
data = json.loads(raw)
render = lambda value: re.sub(r'\{\n\s+"defaultToolsApprovalMode": "approve"\n\s+\}', '{ "defaultToolsApprovalMode": "approve" }', json.dumps(value, ensure_ascii=False, indent=2)) + ("\n" if raw.endswith("\n") else "")
if render(data) != raw: sys.exit("📋️project.json is not in the expected layout; edit by hand")
tools = data["metadata"]["semio"]["dashboard"]["tools"]
if any(tool["id"] in DUPLICATES for tool in tools):
    tools[:] = [tool for tool in tools if tool["id"] not in DUPLICATES]
    for tool in tools:
        name = tool["id"]
        if name in NEW_TEXT and "title" not in tool: tool["title"], tool["description"] = NEW_TEXT[name]
        if name == "mcp-inspector-os":
            at = tool["command"].index("@modelcontextprotocol/inspector")
            tool["command"][at:at + 1] = ["--no-install", "@modelcontextprotocol/inspector@2.19.0"]
        if name in LABELS:
            tool.setdefault("description", {key: tool["title"][key] + "." for key in ("en", "de")})
            tool["description"] = {key: tool["description"][key] + LABELS[name][key] for key in ("en", "de")}
text = render(data)
changed = [(path, text)] if text != raw else []
for target, content in changed:
    print(("would change " if "--check" in sys.argv else "changed ") + str(target))
    if "--check" not in sys.argv: target.write_text(content, encoding="utf-8")
print(len(tools), "tools")
