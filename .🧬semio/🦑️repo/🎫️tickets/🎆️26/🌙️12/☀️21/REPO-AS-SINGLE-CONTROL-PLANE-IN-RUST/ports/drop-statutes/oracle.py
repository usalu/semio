"""🔮️ Checks the hand-written docstring cases once against real parsers: rustc's (parse only), Python's `ast`, TypeScript's, Go's `go/ast` and Roslyn.

Usage, from anywhere: python3 -I oracle.py. Writes nothing into the repository; needs rustc, go, dotnet, Bun and the checked-out `typescript`. Exit 1 when a parser disagrees with a case."""

import ast
import json
import os
import re
import shutil
import subprocess
import tempfile
from pathlib import Path

ROOT = next(p for p in Path(__file__).resolve().parents if (p / "🧰️framework").is_dir())
SOURCE = (Path(__file__).parent / "go.py").read_text(encoding="utf-8")
BASE = "🧰️framework/🛍️products/🦑️repo/🔨️modules/"
space = {"json": json, "REPOSITORY": ROOT, "BASE": BASE}
for name in ("MARKERS =", "EMOJI_ID, NATIVE_ID, LICENSE_ID ="):
    exec(re.search(rf"^{re.escape(name)}.*$", SOURCE, re.M)[0], space)
exec(SOURCE[SOURCE.index("def vector("):SOURCE.index("def transform_tests():")], space)
document = json.loads(space["vectors"]())
EMOJI_ID, NATIVE_ID, LICENSE_ID = document["kinds"]
BUN = shutil.which("bun") or str(sorted(Path.home().glob("Library/Caches/semio/runtimes/bun/*/bun"))[0])

GO = '''package main

import (
	"encoding/json"
	"go/ast"
	"go/parser"
	"go/token"
	"os"
	"strings"
)

func main() {
	var sources []string
	json.NewDecoder(os.Stdin).Decode(&sources)
	facts := []map[string]any{}
	for _, source := range sources {
		file, err := parser.ParseFile(token.NewFileSet(), "a.go", "package p\\n\\n"+source, parser.ParseComments)
		fact := map[string]any{"valid": err == nil, "defined": false}
		for _, declaration := range file.Decls {
			if function, ok := declaration.(*ast.FuncDecl); ok {
				fact["defined"], fact["exported"], fact["native"] = true, function.Name.IsExported(), true
				if function.Doc != nil {
					fact["doc"] = strings.SplitN(function.Doc.Text(), "\\n", 2)[0]
					if strings.HasPrefix(function.Doc.List[0].Text, "// #region") {
						delete(fact, "doc")
					}
				}
			}
		}
		facts = append(facts, fact)
	}
	json.NewEncoder(os.Stdout).Encode(facts)
}
'''

TYPESCRIPT = '''import ts from "%s";
const facts = JSON.parse(await Bun.stdin.text()).map((source) => {
  const file = ts.createSourceFile("a.ts", source, ts.ScriptTarget.Latest, true);
  const node = file.statements.find((statement) => ts.isFunctionDeclaration(statement));
  if (!node) return { valid: file.parseDiagnostics.length === 0, defined: false };
  const comments = ts.getLeadingCommentRanges(source, node.getFullStart()) ?? [];
  const all = comments.map((range) => source.slice(range.pos, range.end)).filter((text) => !text.includes("region") && !text.includes("SPDX"));
  const texts = all.at(-1)?.startsWith("/*") ? all.slice(-1) : all;
  const lines = texts.join("\\n").split("\\n").map((line) => line.replace(/^\\s*(\\/\\*\\*?|\\/\\/|\\*+\\/|\\*)/, "").replace(/\\*+\\/\\s*$/, "").trim()).filter(Boolean);
  const exported = (ts.getModifiers(node) ?? []).some((modifier) => modifier.kind === ts.SyntaxKind.ExportKeyword);
  return { valid: file.parseDiagnostics.length === 0, defined: true, exported, doc: lines[0], native: texts.some((text) => text.startsWith("/**")) };
});
console.log(JSON.stringify(facts));
'''

CSHARP = '''#r "%s"
#r "%s"
open System
open System.Text.Json
open Microsoft.CodeAnalysis.CSharp
open Microsoft.CodeAnalysis.CSharp.Syntax
let sources = JsonSerializer.Deserialize<string[]>(stdin.ReadToEnd())
let facts =
    [| for source in sources do
         let tree = CSharpSyntaxTree.ParseText(source)
         let node = tree.GetRoot().DescendantNodes() |> Seq.pick (fun n -> match n with :? ClassDeclarationSyntax as c -> Some c | _ -> None)
         let lines =
             node.GetLeadingTrivia().ToFullString().Split('\\n')
             |> Array.filter (fun line -> line.Trim().StartsWith("///"))
             |> Array.map (fun line -> line.Trim().TrimStart('/').Replace("<summary>", "").Replace("</summary>", "").Trim())
             |> Array.filter (fun line -> line <> "")
         yield {| valid = Seq.isEmpty (tree.GetDiagnostics()); defined = true; exported = node.Modifiers.ToString().Contains("public"); doc = Array.tryHead lines |> Option.toObj; native = node.GetLeadingTrivia().ToFullString().Contains("///") |} |]
printfn "%%s" (JsonSerializer.Serialize(facts))
'''


def run(command, payload, **options):
    done = subprocess.run(command, input=payload, capture_output=True, text=True, encoding="utf-8", **options)
    if done.returncode != 0:
        raise SystemExit(f"{command[0]} failed\n{done.stdout}{done.stderr}")
    return done.stdout


def unescape(text):
    """🔡️ Turns the body of a Rust `Debug` string back into the string."""
    return re.sub(r"\\(u\{([0-9a-f]+)\}|.)", lambda found: chr(int(found[2], 16)) if found[2] else {"n": "\n", "t": "\t"}.get(found[1], found[1]), text)


def rust(source):
    """🦀️ The first function item of rustc's syntax tree: visibility and documentation attributes."""
    done = subprocess.run(["rustc", "-Z", "unpretty=ast-tree", "--edition", "2021", "--crate-type", "lib", "-"], input=source, capture_output=True, text=True, cwd=ROOT, env=dict(os.environ, RUSTC_BOOTSTRAP="1"))
    items = re.split(r"^        Item \{$", done.stdout, flags=re.M)[1:]
    item = next((one for one in items if re.search(r"^            kind: Fn\($", one, re.M)), None)
    if item is None:
        return {"valid": done.returncode == 0, "defined": False}
    docs = [unescape(text).strip() for text in re.findall(r'kind: DocComment\(\s*\w+,\s*"((?:[^"\\]|\\.)*)"', item.split("\n            id:", 1)[0])]
    public = re.search(r"^            vis: Visibility \{\n                kind: Public", item, re.M)
    doc, native = next((line for line in docs if line), None), True
    if doc is None:
        above = source.split("\n")[: next(at for at, line in enumerate(source.split("\n")) if line.lstrip().startswith(("pub ", "fn ")))]
        if above and above[-1].startswith("//") and "region" not in above[-1]:
            doc, native = above[-1].lstrip("/ "), False
    return {"valid": done.returncode == 0, "defined": True, "exported": bool(public), "doc": doc, "native": native}


def python(source):
    """🐍️ `ast` for the definition and its body docstring, the comment lines above its decorators otherwise."""
    node = next((one for one in ast.parse(source).body if isinstance(one, ast.FunctionDef)), None)
    if node is None:
        return {"valid": True, "defined": False}
    body = ast.get_docstring(node)
    above = source.split("\n")[: min([node.lineno, *(d.lineno for d in node.decorator_list)]) - 1]
    comments = []
    while above and above[-1].startswith("#") and "region" not in above[-1]:
        comments.insert(0, above.pop().lstrip("# "))
    doc = body.strip().split("\n")[0] if body else next((line for line in comments if line), None)
    return {"valid": True, "defined": True, "exported": not node.name.startswith("_"), "doc": doc, "native": body is not None}


cases = document["cases"]
by_suffix = {suffix: [at for at, case in enumerate(cases) if case["file"].endswith(suffix)] for suffix in (".rs", ".py", ".go", ".ts", ".cs")}
facts = [None] * len(cases)
for at in by_suffix[".rs"]:
    facts[at] = rust(cases[at]["content"])
for at in by_suffix[".py"]:
    facts[at] = python(cases[at]["content"])
with tempfile.TemporaryDirectory() as folder:
    folder = Path(folder)
    (folder / "facts.go").write_text(GO, encoding="utf-8")
    compiler = next((ROOT / "node_modules/typescript/lib").glob("typescript.js"))
    (folder / "facts.ts").write_text(TYPESCRIPT % compiler.as_posix(), encoding="utf-8")
    roslyn = sorted(Path(os.path.realpath(shutil.which("dotnet"))).parent.glob("**/Roslyn/bincore/Microsoft.CodeAnalysis.CSharp.dll")) or sorted(Path.home().glob("Library/Caches/semio/**/Roslyn/bincore/Microsoft.CodeAnalysis.CSharp.dll"))
    for suffix, command, options in ((".go", ["go", "run", str(folder / "facts.go")], {"cwd": folder, "env": dict(os.environ, GOPROXY="off", GOTOOLCHAIN="local", GOFLAGS="", GOWORK="off")}), (".ts", [BUN, str(folder / "facts.ts")], {"cwd": folder}), (".cs", None, {})):
        if suffix == ".cs":
            if not roslyn:
                print("no Roslyn found: C# cases not checked")
                continue
            (folder / "facts.fsx").write_text(CSHARP % (roslyn[-1].parent / "Microsoft.CodeAnalysis.dll", roslyn[-1]), encoding="utf-8")
            command = ["dotnet", "fsi", str(folder / "facts.fsx")]
        for at, fact in zip(by_suffix[suffix], json.loads(run(command, json.dumps([cases[at]["content"] for at in by_suffix[suffix]]), **options).strip().split("\n")[-1])):
            facts[at] = fact

PICTURES = '''const strip = (part) => part.replace(/^(\\p{Extended_Pictographic}|\\uFE0F|\\u200D)+/u, "");
const { docs, paths } = JSON.parse(await Bun.stdin.text());
console.log(JSON.stringify({ emoji: docs.map((doc) => /^(\\p{Extended_Pictographic}|.[\\uFE0F\\u20E3])/u.test(doc ?? "")), tests: paths.map((path) => path.split("/").slice(0, -1).some((part) => ["tests", "test", "benchmark", "fixtures"].includes(strip(part)))) }));'''
pictures = json.loads(run([BUN, "-e", PICTURES], json.dumps({"docs": [(fact or {}).get("doc") for fact in facts], "paths": [case["file"] for case in cases]})))

disagreements, invalid, unchecked = [], [], 0
for case, fact, emoji, test in zip(cases, facts, pictures["emoji"], pictures["tests"]):
    if fact is None:
        unchecked += 1
        continue
    expected = [] if LICENSE_ID not in "".join(case["breaches"]) else [breach for breach in case["breaches"] if breach.startswith(LICENSE_ID)]
    if fact["defined"] and not test and fact.get("doc"):
        line = next(number for number, text in enumerate(case["content"].split("\n"), 1) if text.lstrip().startswith(("pub ", "fn ", "export ", "public ", "func ", "def ")))
        expected += [f"{NATIVE_ID}:{line}"] * (not fact["native"]) + [f"{EMOJI_ID}:{line}"] * (fact["native"] and fact["exported"] and not emoji)
    if not fact["valid"]:
        invalid.append(case["name"])
    if sorted(expected) != case["breaches"]:
        disagreements.append((case["name"], case["breaches"], sorted(expected), fact))
print(f"{len(cases)} cases, {len(cases) - unchecked} checked, {len(disagreements)} disagreements")
print("sources the parser reports errors for:", invalid)
for row in disagreements:
    print(json.dumps(row, ensure_ascii=False))
raise SystemExit(1 if disagreements else 0)
