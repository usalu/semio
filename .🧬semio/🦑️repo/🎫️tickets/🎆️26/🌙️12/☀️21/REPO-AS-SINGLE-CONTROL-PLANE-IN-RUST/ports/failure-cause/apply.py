import pathlib, shutil, sys

"""🧾️ Puts the step and the child's last lines of a failed install into its run record; writes nothing without --apply, and with --into writes the patched MCP file there for a test."""
root = pathlib.Path(__file__).resolve().parents[9]
library = root / "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library"
here = pathlib.Path(__file__).resolve().parent
target = library / "⚡️caching/🚀️bootstrap/📦️dependencies/🧾️failure"
mcp = library / "🎛️commands/🛠️dev/mcp-dependencies.ts"
provision = library / "🎛️commands/🗂️registry/🥾️provision/🟦️.ts"
edits = {
    mcp: [
        ("import{DEPENDENCY_PROGRESS_VARIABLE_V1,", "import{failureTailV1}from\"../../⚡️caching/🚀️bootstrap/📦️dependencies/🧾️failure/🟦️.ts\";\nimport{DEPENDENCY_PROGRESS_VARIABLE_V1,"),
        ("  const progress=join(record.directory,\"progress.txt\");\n", "  const progress=join(record.directory,\"progress.txt\"),tail=failureTailV1();\n"),
        ("{...child,[DEPENDENCY_PROGRESS_VARIABLE_V1]:progress},cancelled);", "{...child,[DEPENDENCY_PROGRESS_VARIABLE_V1]:progress},cancelled,line=>tail.add(line));"),
        ("  catch(error){note(error instanceof Error?error.message:String(error));", "  catch(error){for(const line of[...tail.lines(),readDependencyProgressV1(progress)??unreported,error instanceof Error?error.message:String(error)])note(line);"),
    ],
    provision: [
        ("signal: AbortSignal): Promise<void>;\n  write(line: string): void;", "signal: AbortSignal, observe?: (line: string) => void): Promise<void>;\n  write(line: string): void;"),
        ("run: (command, args, cwd, label, environment, signal) => runOwnedCommand(command, [...args], cwd, label, 0, { env: environment, signal, outputStyle: \"stream\", stdout: \"stderr\" }),",
         "run: (command, args, cwd, label, environment, signal, observe) => runOwnedCommand(command, [...args], cwd, label, 0, { env: environment, signal, outputStyle: \"stream\", stdout: \"stderr\", ...(observe ? { onLine: (line: string) => observe(line) } : {}) }),"),
    ],
}
planned = {}
for path, pairs in edits.items():
    text = path.read_text()
    for old, new in pairs:
        if text.count(old) != 1:
            sys.exit(f"anchor {old[:60]!r} found {text.count(old)} times in {path}")
        text = text.replace(old, new)
    planned[path] = text
print("anchors ok")
if "--into" in sys.argv:
    into = pathlib.Path(sys.argv[sys.argv.index("--into") + 1])
    base = mcp.parent
    import re, os
    def absolute(match):
        specifier = match.group(1)
        resolved = os.path.normpath(base / specifier)
        if specifier.endswith("🧾️failure/🟦️.ts"):
            resolved = str(here / "files/🧾️failure/🟦️.ts")
        return f'"{resolved}"'
    into.write_text(re.sub(r'"(\.{1,2}/[^"]+)"', absolute, planned[mcp]))
if "--apply" in sys.argv:
    shutil.copytree(here / "files/🧾️failure", target)
    for path, text in planned.items():
        path.write_text(text)
    print("applied")
