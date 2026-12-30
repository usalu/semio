"""🧹️ Go side of dropping six statutes, counting any licence line and requiring docstring emojis. Without a target nothing is written: `--check` (the default) only reads, `--apply` writes the live tree, `--overlay DIR` writes patched copies there. It compiles the patched analyzer to regenerate the golden list, so run it through `one-at-a-time.sh`."""
import argparse
import hashlib
import json
import os
import re
import shutil
import subprocess
import tempfile
from pathlib import Path

REPOSITORY = next(p for p in Path(__file__).resolve().parents if (p / "🧰️framework").is_dir())
BASE = "🧰️framework/🛍️products/🦑️repo/🔨️modules/"
STATUTES = "📜️statutes/📦️packages/🐹️go/"
MODEL = "📐️model/📦️packages/🐹️go/"
LANGUAGES = "🗣️languages/📦️packages/🐹️go/"
CLIENT = "💻️client/⌨️cli/"
GRAPHQL = "🔗️graphql/📦️packages/🐹️go/"
GOLDEN = "📜️statutes/🧪️tests/🧫️fixtures/🔍️analyze-breaches/🔣️breaches.json"
VECTORS = "📜️statutes/🧪️tests/🧫️fixtures/📖️definition-docstrings/🔣️vectors.json"
NEW = "BreachCodeDefMissingEmoji"
DROPPED = ("BreachCodeSectionOrphanDefinition", "BreachCodeDefMissingSummary", "BreachCodeDefMissingRequirements", "BreachCodeFileMissingHeaderRegion", "BreachCodeFileMissingContributors", "BreachCodeRequirementsSyntax")
DROPPED_IDS = ("code/section/orphan-definition", "code/definition/missing-summary", "code/definition/missing-requirements", "code/file/missing-header-region", "code/file/missing-contributors", "code/requirements/implementation-syntax")
MARKERS = ("SPDX-License-Identifier", "Licensed under", "General Public License", "AGPL", "LGPL", "https://www.gnu.org/licenses/", "MIT License", "Apache License", "Mozilla Public License")
REASON = "An exported definition's docstring starts with an emoji"
SOLUTION = "Start the docstring with a fitting emoji"

parser = argparse.ArgumentParser(allow_abbrev=False)
choice = parser.add_mutually_exclusive_group()
choice.add_argument("--check", action="store_true")
choice.add_argument("--apply", action="store_true")
choice.add_argument("--overlay", type=Path, metavar="DIR")
args = parser.parse_args()
TARGET = REPOSITORY if args.apply else args.overlay.resolve() if args.overlay else None
changed = {}


def disk(name):
    return (REPOSITORY / BASE / name).read_text(encoding="utf-8")


def read(name):
    return changed[name] if name in changed else disk(name)


def fail(name, what):
    raise SystemExit(f"{name}: {what}")


def rx(name, pattern, replacement, count=1, flags=re.S | re.M):
    text, hits = re.subn(pattern, replacement, read(name), flags=flags)
    if hits == 0 or (count and hits != count):
        fail(name, f"pattern {pattern!r} found {hits} times, expected {count or 'at least 1'}")
    changed[name] = text


def sub(name, old, new, count=1):
    hits = read(name).count(old)
    if hits == 0 or (count and hits != count):
        fail(name, f"anchor {old!r} found {hits} times, expected {count or 'at least 1'}")
    changed[name] = read(name).replace(old, new)


def drop_list_lines(name, *constants):
    for constant in constants:
        rx(name, rf"^\t+(?:model\.)?{constant},\n", "", 0)


def drop_entry(name, constant):
    rx(name, rf"^\t(?:model\.)?{constant}: +\{{\n.*?\n\t\}},\n", "")


def drop_function(name, function):
    rx(name, rf"(?:^//[^\n]*\n)*^func (?:\([^)\n]*\) )?{function}\(.*?^\}}\n\n?", "")


def drop_variable(name, variable):
    rx(name, rf"(?:^//[^\n]*\n)*^var {variable} = [^\n]*\n\n?", "")


def drop_subtest(name, title):
    rx(name, rf'^\tt\.Run\("{re.escape(title)}", func\(t \*testing\.T\) \{{\n.*?^\t\}}\)\n\n?', "")


def drop_slice(name, start, end, digest, replacement):
    text = read(name)
    first = text.index(start) if text.count(start) == 1 else fail(name, f"start {start!r} not unique")
    last = text.index(end, first)
    found = hashlib.sha256(text[first:last].encode()).hexdigest()
    if found != digest:
        fail(name, f"the replaced block changed since this script was written ({found})")
    changed[name] = text[:first] + replacement + text[last:]


def used(text, alias):
    return re.search(rf"\b{alias}\.\w", text) is not None


def drop_unused_imports():
    for name in [n for n in changed if n.endswith(".go") and changed[n] is not None]:
        text = changed[name]
        for line, alias, path in re.findall(r'^(\t(?:(\w+) )?"([^"]+)"\n)', text, flags=re.M):
            alias = alias or path.rsplit("/", 1)[-1]
            if used(disk(name), alias) and not used(text.replace(line, ""), alias):
                text = text.replace(line, "")
        changed[name] = text


ABOVE = '''// 🎀️attributeOpeners is what the first line of an attribute block starts with, per language.
var attributeOpeners = map[string]string{"rust": "#[", "typescript": "@", "python": "@", "csharp": "["}

// 🧗️attributeBlockStart returns the first line of the attribute block that ends on line `last`, or zero when none does.
func attributeBlockStart(lines []string, last int, opener string) int {
	if last < 1 {
		return 0
	}
	text := strings.TrimSpace(lines[last-1])
	if strings.HasPrefix(text, opener) {
		return last
	}
	if !strings.HasSuffix(text, "]") && !strings.HasSuffix(text, ")") {
		return 0
	}
	depth := 0
	for number := last; number >= 1 && number > last-40; number-- {
		text = strings.TrimSpace(lines[number-1])
		depth += strings.Count(text, ")") + strings.Count(text, "]") - strings.Count(text, "(") - strings.Count(text, "[")
		if depth <= 0 {
			if strings.HasPrefix(text, opener) {
				return number
			}
			return 0
		}
	}
	return 0
}

// 🪜️%ABOVE% returns the line of the topmost attribute block standing directly above a definition line, or that line itself.
func %ABOVE%(lines []string, line int, langName string) int {
	opener := attributeOpeners[langName]
	for opener != "" {
		top := attributeBlockStart(lines, line-1, opener)
		if top == 0 {
			break
		}
		line = top
	}
	return line
}

'''

DOCSTRING = '''// 🌍️isExportedDefinition reports whether a definition is visible outside its module.
func isExportedDefinition(name string, line string, langName string) bool {
	trimmed := strings.TrimSpace(line)
	switch langName {
	case "rust":
		return strings.HasPrefix(trimmed, "pub ")
	case "typescript":
		return strings.HasPrefix(trimmed, "export ")
	case "csharp":
		return strings.HasPrefix(trimmed, "public ")
	case "go":
		first, _ := utf8.DecodeRuneInString(name)
		return unicode.IsUpper(first)
	case "python":
		return !strings.HasPrefix(line, " ") && !strings.HasPrefix(line, "\\t") && !strings.HasPrefix(name, "_")
	}
	return false
}

// 🧾️jsdocFirstLine returns the topmost text line of the block comment that ends on line index `last`.
func jsdocFirstLine(lines []string, last int) string {
	first := ""
	for index := last; index >= 0; index-- {
		line := strings.TrimSpace(lines[index])
		opens := strings.HasPrefix(line, "/**")
		content := line
		if opens {
			content = strings.TrimPrefix(content, "/**")
		} else if strings.HasPrefix(content, "* ") {
			content = content[2:]
		} else if content == "*" || content == "*/" || content == "**/" {
			continue
		}
		content = strings.TrimSpace(content)
		if strings.HasSuffix(content, "*/") {
			content = strings.TrimSpace(strings.TrimSuffix(strings.TrimSuffix(content, "**/"), "*/"))
		}
		if strings.HasPrefix(content, "* ") {
			content = strings.TrimSpace(content[2:])
		}
		if content != "" {
			first = content
		}
		if opens {
			break
		}
	}
	return first
}

// 🐍️pythonBodyDocstring returns the first text line of the docstring inside a Python body and whether there is one.
func pythonBodyDocstring(lines []string, start int) (string, bool) {
	depth := strings.Count(lines[start-1], "(") - strings.Count(lines[start-1], ")")
	body := start
	if depth > 0 {
		for index := start; index < len(lines) && index < start+15; index++ {
			depth += strings.Count(lines[index], "(") - strings.Count(lines[index], ")")
			if depth <= 0 {
				body = index + 1
				break
			}
		}
	}
	for index := body; index < len(lines) && index < body+5; index++ {
		trimmed := strings.TrimSpace(lines[index])
		if trimmed == "" {
			continue
		}
		for _, quote := range []string{`"""`, `\'\'\'`} {
			if !strings.HasPrefix(trimmed, quote) {
				continue
			}
			opened := strings.TrimPrefix(trimmed, quote)
			if closing := strings.Index(opened, quote); closing >= 0 {
				return strings.TrimSpace(opened[:closing]), true
			}
			text := strings.TrimSpace(opened)
			for next := index + 1; text == "" && next < len(lines); next++ {
				line := strings.TrimSpace(lines[next])
				text = strings.TrimSpace(strings.TrimSuffix(line, quote))
				if strings.HasSuffix(line, quote) {
					break
				}
			}
			return text, true
		}
		break
	}
	return "", false
}

// 🔖️isRegionComment reports whether a comment line marks a region, which documents nothing.
func isRegionComment(line string, commentPrefix string) bool {
	text := strings.TrimSpace(strings.TrimPrefix(line, commentPrefix))
	for _, marker := range []string{"#region", "#endregion", "region ", "endregion"} {
		if strings.HasPrefix(text, marker) {
			return true
		}
	}
	return false
}

// 🗒️aboveNotes steps over the plain comments and further attributes between a documentation comment and its definition.
func aboveNotes(lines []string, top int, langName string) int {
	if langName != "rust" && langName != "csharp" && langName != "typescript" {
		return top
	}
	for top >= 2 {
		text := strings.TrimSpace(lines[top-2])
		if !strings.HasPrefix(text, "//") || strings.HasPrefix(text, "///") || isRegionComment(text, "//") {
			break
		}
		top = %ABOVE%(lines, top-1, langName)
	}
	return top
}

// 😀️startsWithEmoji reports whether a docstring line opens with a pictograph, the forms a variation selector turns into one included.
func startsWithEmoji(text string) bool {
	runes := []rune(text)
	if len(runes) > 1 && (runes[1] == 0xFE0F || runes[1] == 0x20E3) || len(runes) > 0 && runes[0] >= 0x1F000 && runes[0] <= 0x1FAFF {
		return true
	}
	emoji, _ := %EMOJI%(text)
	return emoji != ""
}

// 📜️definitionDocstring returns the first text line of the docstring of a definition and whether it is written in the native format.
func definitionDocstring(lines []string, start int, langName string, commentPrefix string) (string, bool) {
	top := %ABOVE%(lines, start, langName)
	above := aboveNotes(lines, top, langName) - 2
	native, isNative := "", false
	switch langName {
	case "typescript":
		if above >= 0 && strings.HasSuffix(strings.TrimSpace(lines[above]), "*/") {
			return jsdocFirstLine(lines, above), true
		}
	case "csharp", "rust":
		for index := above; index >= 0 && strings.HasPrefix(strings.TrimSpace(lines[index]), "///"); index-- {
			isNative = true
			text := strings.TrimSpace(strings.TrimPrefix(strings.TrimSpace(lines[index]), "///"))
			text = strings.TrimSpace(strings.TrimSuffix(strings.TrimPrefix(text, "<summary>"), "</summary>"))
			if text != "" && text != "<remarks>" && text != "</remarks>" {
				native = text
			}
		}
		if isNative {
			return native, true
		}
	case "python":
		native, isNative = pythonBodyDocstring(lines, start)
	}
	comment := ""
	for index := top - 2; index >= 0; index-- {
		line := strings.TrimSpace(lines[index])
		if line == "" || !strings.HasPrefix(line, commentPrefix) || isRegionComment(line, commentPrefix) {
			break
		}
		if text := strings.TrimSpace(strings.TrimPrefix(line, commentPrefix)); text != "" {
			comment = text
		}
	}
	if isNative && comment == "" {
		return native, true
	}
	if native == "" {
		native = comment
	}
	return native, langName == "go"
}

'''

LOOP = '''		if !language.SupportsDefinitions() || %TEST%(file) {
			continue
		}
		langName := language.Name()
		for _, def := range language.ParseDefinitions(content, lines) {
			if def.Start < 1 || def.Start > len(lines) {
				continue
			}
			docstring, isNativeDocstring := definitionDocstring(lines, def.Start, langName, commentPrefix)
			if docstring == "" {
				continue
			}
			if !isNativeDocstring {
				breachs = append(breachs, ctx.CreateBreach(
					fmt.Sprintf("Definition \\"%s\\" is not using native docstring format in %s:%d", def.Name, file, def.Start),
					%MODEL%BreachCodeDefNotNativeDocstring,
					fmt.Sprintf("%s::%s", file, def.Name), def.Start, 0, def.Name))
			}
			if !isNativeDocstring || !isExportedDefinition(def.Name, lines[def.Start-1], langName) {
				continue
			}
			if !startsWithEmoji(docstring) {
				breachs = append(breachs, ctx.CreateBreach(
					fmt.Sprintf("Docstring of exported definition \\"%s\\" does not start with an emoji in %s:%d", def.Name, file, def.Start),
					%MODEL%BreachCodeDefMissingEmoji,
					fmt.Sprintf("%s::%s", file, def.Name), def.Start, 0, def.Name))
			}
		}
'''


def add_imports(name, *imports):
    for alias, path in imports:
        if f'"{path}"' not in read(name):
            sub(name, "import (\n", f'import (\n\t{alias} "{path}"\n')


TEST_FOLDERS = '''// 🗂️isTestFolder reports whether a folder name, its leading emoji stripped, holds tests, benchmarks or fixtures.
func isTestFolder(part string) bool {
	_, folder := %EMOJI%(part)
	switch folder {
	case "tests", "test", "benchmark", "fixtures":
		return true
	}
	switch filepath.Ext(folder) {
	case ".tests", ".test", ".benchmark":
		return true
	}
	return false
}

'''


def test_folders(name, emoji):
    rx(name, r'^\tif strings\.Contains\(normalized, "/tests/"\).*?^\t\}\n', lambda m: '\tparts := strings.Split(normalized, "/")\n\tif slices.ContainsFunc(parts[:len(parts)-1], isTestFolder) {\n\t\treturn true\n\t}\n')
    rx(name, r"(?=^(?://[^\n]*\n)+^func [iI]sTestOrBenchmarkFile\()", lambda m: TEST_FOLDERS.replace("%EMOJI%", emoji))
    add_imports(name, ("slices", "slices"))


def policies(model, info_table, table_prefix, registry, header, sections, spec, codepolicy, digest, emoji, test_file, above):
    drop_list_lines(registry, "BreachCodeSectionOrphanDefinition", "BreachCodeFileMissingHeaderRegion", "BreachCodeFileMissingContributors")
    rx(registry, r'^\t{3}\{\n\t{4}Name: +"Requirements",\n\t{4}Description: "Specification content breachs",\n.*?^\t{3}\},\n', "")
    rx(registry, rf"^(\t+){model.replace('.', chr(92) + '.')}BreachCodeDefMissingSummary,\n", rf"\g<1>{model}{NEW},\n")
    drop_list_lines(registry, "BreachCodeDefMissingRequirements")

    for constant in DROPPED:
        drop_entry(info_table, constant)
    rx(info_table, rf"^(\t(?:model\.)?BreachCodeDefNotNativeDocstring: +\{{\n.*?\n\t\}},\n)", lambda m: m[1] + f'\t{table_prefix}{NEW}: {{\n\t\tKind:        {table_prefix}{NEW},\n\t\tPriority:    {table_prefix}BreachPriorityLow,\n\t\tReason:      "{REASON}",\n\t\tSolution:    "{SOLUTION}",\n\t\tAutofixable: false,\n\t}},\n')

    markers = ", ".join(json.dumps(m) for m in MARKERS)
    rx(header, r"agplMarkers := \[\]string\{[^}\n]*\}", lambda m: f"licenseMarkers := []string{{{markers}}}")
    sub(header, "range agplMarkers", "range licenseMarkers", 2)
    rx(header, r'(if headerSection == nil \{\n)\t\t\tbreachs = append\(breachs, ctx\.CreateBreach\(\n\t\t\t\tfmt\.Sprintf\("Missing header region in %s", file\),\n.*?\n(\t\t\tcontinue\n)', r"\1\2")
    rx(header, r"^\t\thasContributors := false\n.*?headerSection\.StartLine, 0, \"\"\)\)\n\t\t\}\n", "")
    drop_function(header, "requirementsPolicy")
    drop_function(codepolicy[0], "hasImplementationSyntax")
    sub(codepolicy[1], "\tbreachs = append(breachs, requirementsPolicy(ctx)...)\n", "")
    drop_variable(codepolicy[0], "specImplSyntaxBacktick")
    drop_variable(codepolicy[0], "specImplSyntaxFuncCall")

    drop_function(sections[1], "requiresDefinitionRequirements")
    drop_function(sections[1], "isExportedDefinition")
    test_folders(sections[0] if test_file == "IsTestOrBenchmarkFile" else header, emoji)
    helpers = (ABOVE + DOCSTRING).replace("%ABOVE%", above).replace("%EMOJI%", emoji)
    section_file = sections[0]
    rx(section_file, r"(?=^(?://[^\n]*\n)+^func sectionPolicy\()", lambda m: helpers)
    add_imports(section_file, ("unicode", "unicode"), ("utf8", "unicode/utf8"))
    loop = LOOP.replace("%TEST%", test_file).replace("%MODEL%", model).replace("%EMOJI%", emoji)
    drop_slice(section_file, "\t\tcovered := make([]bool, len(lines))\n", "\t}\n\treturn ctx.FilterIgnored(breachs)\n}", digest, loop)

    rx(spec, r"lineIndex := (def|d)\.Start - 2;", lambda m: f"lineIndex := {above}(lines, {m[1]}.Start, language.Name()) - 2;", 2)


def languages(folder, files, interface):
    for name in files:
        rx(folder + name, r"(?:^//[^\n]*\n)*^func \([^)\n]*\) ExtraOrphanDefinitions\(.*?^\}\n\n?", "", 0)
    sub(folder + interface, "\tExtraOrphanDefinitions(lines []string) []DefinitionRange\n", "")


def transform_sources():
    policies("model.", MODEL + "📊️statute-info-table/🐹️.go", "", STATUTES + "🏛️core/🐹️.go", STATUTES + "📑️text-policies/🐹️.go",
             (STATUTES + "🧩️section-policy/🐹️.go",) * 2, STATUTES + "📖️spec-lines/🐹️.go",
             (STATUTES + "📖️spec-lines/🐹️.go", STATUTES + "📑️text-policies/🐹️.go"),
             "34a06280ee844d94a72a775fbc1820b9e6d4dd4f76ca98e6d56857ac3a96e721", "languages.ExtractEntityEmoji", "IsTestOrBenchmarkFile", "AboveAttributes")
    drop_variable(STATUTES + "🧩️section-policy/🐹️.go", "definitionModifierWords")
    drop_function(STATUTES + "🧩️section-policy/🐹️.go", "stripDefinitionModifierWords")
    sources = STATUTES + "🗃️sources/🐹️.go"
    sub(sources, "\tbreachs = append(breachs, requirementsPolicy(ctx)...)\n\treturn", "\treturn")
    sub(sources, '\t\tcase "code/requirements":\n\t\t\tbreachs = append(breachs, requirementsPolicy(ctx)...)\n', "")
    sub(sources, "run the header, section and requirements policies", "run the header and section policies")

    policies("", CLIENT + "📜️statutes/🐹️.go", "", CLIENT + "🧊️policy-registry/🐹️.go", CLIENT + "🛂️header-requirements-policies/🐹️.go",
             (CLIENT + "📐️section-policy/🐹️.go", CLIENT + "🛂️header-requirements-policies/🐹️.go"), CLIENT + "🧿️policy-context/🐹️.go",
             (CLIENT + "🧿️policy-context/🐹️.go", CLIENT + "🗒️docs-policies/🐹️.go"),
             "a7b490065cafbff3f191428b049763d34ab1d6f992216f39b7e9d49a209a4fda", "extractEntityEmoji", "isTestOrBenchmarkFile", "aboveAttributes")

    languages(LANGUAGES, ("⏳️rust/🐹️.go", "🎚️go/🐹️.go", "🪅️ruby/🐹️.go", "🎽️language-base/🐹️.go"), "🎽️language-base/🐹️.go")
    sub(LANGUAGES + "⏳️rust/🐹️.go", "headers, comments and orphan definitions.", "headers and comments.")
    sub(LANGUAGES + "🎚️go/🐹️.go", "orphan definitions, imports and package extraction.", "imports and package extraction.")
    sub(LANGUAGES + "🪅️ruby/🐹️.go", "definition parsing and orphan definitions.", "definition parsing.")
    rx(LANGUAGES + "🏛️core/🐹️.go", r"^\tOrphanDefinitions +string[^\n]*\n", "")
    languages(CLIENT, ("⏳️language-rust-ruby/🐹️.go", "🎚️language-go-python-csharp/🐹️.go", "🪶️language-comment-scan/🐹️.go"), "🎽️language-base/🐹️.go")
    for spec in (STATUTES + "📖️spec-lines/🐹️.go", CLIENT + "🧿️policy-context/🐹️.go"):
        sub(spec, "\textras := language.ExtraOrphanDefinitions(lines)\n\tallDefs := append(defs, extras...)\n\tfor _, d := range allDefs {\n", "\tfor _, d := range defs {\n")

    autofix = GRAPHQL + "🩹️autofix/🐹️.go"
    for case, method in (("BreachCodeFileMissingHeaderRegion", "fixMissingHeaderRegion"), ("BreachCodeDefMissingSummary", "fixMissingSummary"), ("BreachCodeDefMissingRequirements", "fixMissingRequirements")):
        sub(autofix, f"\tcase model.{case}:\n\t\ts.{method}(v)\n", "")
    drop_function(autofix, "fixMissingHeaderRegion")
    for name in ("📝️autofix-summary/🐹️.go", "🏪️autofix-requirements/🐹️.go"):
        read(GRAPHQL + name)
        changed[GRAPHQL + name] = None
    docstring = GRAPHQL + "📑️autofix-docstring/🐹️.go"
    sub(docstring, "\t\tdefLineNum := v.Line\n", "\t\tdefLineNum := v.Line\n\t\taboveLine := statutespkg.AboveAttributes(s.lines, defLineNum, langName)\n")
    sub(docstring, "commentStartIdx := defLineNum - 1\n", "commentStartIdx := aboveLine - 1\n", 2)
    sub(docstring, "lineIndex := defLineNum - 2;", "lineIndex := aboveLine - 2;", 3)
    sub(docstring, "s.lines[defLineNum-1:]...", "s.lines[aboveLine-1:]...")
    sub(docstring, "s.lines[defLineNum-1:bodyStart]...", "s.lines[aboveLine-1:bodyStart]...")

    constants = MODEL + "⚖️statutes/🐹️.go"
    for constant in DROPPED:
        rx(constants, rf"^const {constant} Statute = [^\n]*\n\n?", "")
    rx(constants, r"^(const BreachCodeDefNotNativeDocstring Statute = [^\n]*\n)", rf'\1\nconst {NEW} Statute = "code/definition/missing-emoji"\n')
    client_constants = CLIENT + "📜️statutes/🐹️.go"
    for constant in DROPPED:
        rx(client_constants, rf"^\t{constant} +Statute = [^\n]*\n", "")
    rx(client_constants, r"^(\tBreachCodeDefNotNativeDocstring( +)Statute = [^\n]*\n)", lambda m: m[1] + f'\t{NEW}{" " * (len("BreachCodeDefNotNativeDocstring") + len(m[2]) - len(NEW))}Statute = "code/definition/missing-emoji"\n')


def clean_test(name):
    text = read(name)
    before = text
    text = re.sub(r'^\t\t\{\n\t\t\tpath: [^\n]*\n\t\t\trequiredKinds: +\[\](?:model\.)?Statute\{(?:model\.)?BreachCodeDefMissingSummary\},\n\t\t\},\n', "", text, flags=re.M)
    for constant in DROPPED:
        text = re.sub(rf"^\t+(?:model\.)?{constant},\n", "", text, flags=re.M)
    text = text.replace("BreachCodeFileMissingHeaderRegion", "BreachCodeFileMissingLicense")
    text = text.replace("code/file/missing-header-region", "code/file/missing-license").replace("Code#File#Missing Header Region", "Code#File#Missing License")
    if text == before:
        fail(name, "expected a mention of a dropped statute")
    changed[name] = text


GO_TEST = '''
// 🧫️docstringVectors is the shared table of licence and docstring decisions.
type docstringVectors struct {
	Kinds []model.Statute `json:"kinds"`
	Cases []struct {
		Name     string   `json:"name"`
		File     string   `json:"file"`
		Content  string   `json:"content"`
		Breaches []string `json:"breaches"`
	} `json:"cases"`
}

func TestLicenceAndDocstringVectors(t *testing.T) {
	data, err := os.ReadFile(sandbox.OriginPath("..", "..", "🧪️tests", "🧫️fixtures", "📖️definition-docstrings", "🔣️vectors.json"))
	if err != nil {
		t.Fatalf("failed to read vectors: %v", err)
	}
	var vectors docstringVectors
	if err := json.Unmarshal(data, &vectors); err != nil {
		t.Fatalf("failed to decode vectors: %v", err)
	}
	for _, vector := range vectors.Cases {
		found := []string{}
		for _, breach := range Analyze(NewSourceSet([]SourceFile{{Path: vector.File, Content: vector.Content}})) {
			if slices.Contains(vectors.Kinds, breach.Kind) {
				found = append(found, fmt.Sprintf("%s:%d", breach.Kind, breach.Line))
			}
		}
		slices.Sort(found)
		if !slices.Equal(found, vector.Breaches) {
			t.Errorf("%s: got %v, want %v", vector.Name, found, vector.Breaches)
		}
	}
}
'''

EMOJI_ID, NATIVE_ID, LICENSE_ID = "code/definition/missing-emoji", "code/definition/wrong-format/not-native-docstring", "code/file/missing-license"


def vector(name, file, body, *kinds, licence="SPDX-License-Identifier: AGPL-3.0-or-later", header=True):
    prefix = "#" if file.endswith(".py") else "//"
    lines = [f"{prefix} #region 🔖️Header", f"{prefix} {licence}", f"{prefix} #endregion 🔖️Header", ""] if header else []
    start = len(lines) + 1
    content = "\n".join(lines + body) + "\n"
    definition = next((start + index for index, line in enumerate(body) if line.lstrip().startswith(("pub ", "fn ", "export ", "public ", "func ", "def "))), 0)
    breaches = [f"{kind}:{1 if kind == LICENSE_ID else definition}" for kind in kinds]
    return {"name": name, "file": file, "content": content, "breaches": sorted(breaches)}


def vectors():
    cases = [
        *(vector(f"rust emoji {sign}", "src/a.rs", [f"/// {sign} Does.", "pub fn add() {}"]) for sign in ("#⃣", "🆔️", "🆕️", "🈵️", "⬇️", "⏰️", "▭️", "¶️", "〰️", "🧩")),
        vector("rust exported without emoji", "src/a.rs", ["/// Adds.", "pub fn add() {}"], EMOJI_ID),
        vector("rust docstring above multi-line attributes", "src/a.rs", ["/// ➕️ Adds.", "#[inline]", "#[cfg_attr(", "    test,", "    allow(dead_code)", ")]", "pub fn add() {}"]),
        vector("rust attributes hide no missing emoji", "src/a.rs", ["/// Adds.", "#[inline]", "pub fn add() {}"], EMOJI_ID),
        vector("rust private definition needs none", "src/a.rs", ["/// Adds.", "fn add() {}"]),
        vector("rust docstring above an attribute with a blank line inside", "src/a.rs", ["/// Adds.", "#[cfg_attr(", "", "    test, allow(dead_code))]", "pub fn add() {}"], EMOJI_ID),
        vector("no docstring is no finding", "src/a.rs", ["pub fn add() {}"]),
        vector("typescript docstring above a decorator", "src/a.ts", ["/**", " * Adds.", " **/", "@sealed", "export function add() {}"], EMOJI_ID),
        vector("typescript emoji is the topmost line", "src/a.ts", ["/**", " * ➕️ Adds.", " * More.", " **/", "export function add() {}"]),
        vector("typescript line comment is not native", "src/a.ts", ["// Adds.", "export function add() {}"], NATIVE_ID),
        vector("typescript docstring above a line comment", "src/a.ts", ["/** ➕️ Adds. */", "// a note", "export function add() {}"]),
        vector("rust docstring above a line comment", "src/a.rs", ["/// Adds.", "// ➕️ a note", "pub fn add() {}"], EMOJI_ID),
        vector("rust docstring above a comment and an attribute", "src/a.rs", ["/// ➕️ Adds.", "// a note", "#[inline]", "// another", "pub fn add() {}"]),
        vector("rust region marker is no docstring", "src/a.rs", ["//#region 🔖️Selection", "pub fn add() {}"]),
        vector("rust plain comment is not native and needs no emoji", "src/a.rs", ["// adds", "pub fn add() {}"], NATIVE_ID),
        vector("go region marker is no docstring", "src/a.go", ["// #region 🔖️Selection", "func Add() {}"]),
        vector("python region marker is no docstring", "src/a.py", ["# region Selection", "def add():", "    pass"]),
        vector("csharp summary above an attribute", "src/A.cs", ["/// <summary>Adds.</summary>", "[Obsolete]", "public class A {}"], EMOJI_ID),
        vector("python docstring without emoji", "src/a.py", ["def add():", '    """Adds."""', "    pass"], EMOJI_ID),
        vector("python docstring with emoji", "src/a.py", ["def add():", '    """', "    ➕️ Adds.", '    """', "    pass"]),
        vector("python comment above a decorator", "src/a.py", ["# ➕️ Adds.", "@cached", "def add():", "    pass"], NATIVE_ID),
        vector("python private definition needs none", "src/a.py", ["def _add():", '    """Adds."""', "    pass"]),
        vector("go exported without emoji", "src/a.go", ["// Add adds.", "func Add() {}"], EMOJI_ID),
        vector("go unexported needs none", "src/a.go", ["// add adds.", "func add() {}"]),
    ]
    taxonomy = json.loads((REPOSITORY / BASE / "📚️library/🔣️taxonomy.json").read_text(encoding="utf-8"))
    tests, fixtures = taxonomy["testsDirName"], taxonomy["testFixturesDirName"]
    for language, file, body in (("rust", "🦀️.rs", ["/// Adds.", "pub fn add() {}"]), ("typescript", "🟦️.ts", ["/** Adds. */", "export function add() {}"]),
                                 ("python", "🐍️.py", ["def add():", '    """Adds."""', "    pass"]), ("go", "🐹️.go", ["// Add adds.", "func Add() {}"]),
                                 ("csharp", "A.cs", ["/// <summary>Adds.</summary>", "public class A {}"])):
        cases.append(vector(f"{language} test folder behind an emoji", f"src/{tests}/🔬️unit/{file}", body))
        cases.append(vector(f"{language} declared fixture folder", f"src/{fixtures}/{file}", body))
        cases.append(vector(f"{language} contests is no test folder", f"src/🏁️contests/{file}", body, EMOJI_ID))
    cases.append(vector("test folder at the root without emoji", "tests/a.rs", ["/// Adds.", "pub fn add() {}"]))
    cases.append(vector("latest is no test folder", "src/latest/a.rs", ["/// Adds.", "pub fn add() {}"], EMOJI_ID))
    for marker in MARKERS:
        cases.append(vector(f"licence marker {marker}", "src/b.ts", [], licence=marker))
    cases.append(vector("header without a licence line", "src/b.ts", [], LICENSE_ID, licence="Nothing here."))
    cases.append(vector("no header region is no licence finding", "src/b.ts", ["export function add() {}"], header=False))
    document = {"$comment": "🧫️ Which licence and docstring statutes a source raises. `breaches` are `statute:line` rows of the listed kinds, sorted.", "kinds": [EMOJI_ID, NATIVE_ID, LICENSE_ID], "cases": cases}
    return json.dumps(document, ensure_ascii=False, indent=2) + "\n"


def move_analysed_fixtures():
    """🚚️ Mounts the fixtures the analyser is meant to judge outside any test folder, since test folders are exempt."""
    statutes = BASE + "📜️statutes"
    mounted, sample = statutes + "/🧪️tests/🧫️fixtures", statutes + "/📁️sample"
    for name in (CLIENT + "🧪️tests/📋️policy-commands-and-breach-fixtures/🐹️.go", CLIENT + "🧪️tests/📖️header-and-technology-docs/🐹️.go", "🗂️codebase/🧪️tests/🔬️unit/🐹️.go"):
        sub(name, mounted + "/📁️some", sample + "/📁️some", 0)
    for name in (CLIENT + "🧪️tests/🎼️executor-harness/🐹️.go", "🗂️codebase/🧪️tests/🔬️unit/🐹️.go"):
        sub(name, f'const statuteFixtureRoot = "{mounted}"', f'const statuteFixtureRoot = "{sample}"')


def transform_tests():
    move_analysed_fixtures()
    for name in ("📜️statutes/🧪️tests/🔬️unit/🐹️.go", "📐️model/🧪️tests/⚖️statutes/🐹️.go", "📐️model/🧪️tests/🧷️artifact-uri/🐹️.go", "🌳️tree/🧪️tests/🔬️unit/🐹️.go",
                 "🏠️workspace/🧪️tests/🔬️unit/🐹️.go", "🗂️codebase/🧪️tests/🔬️unit/🐹️.go", CLIENT + "🧪️tests/🌈️emoji-variation-and-fix-scopes/🐹️.go",
                 CLIENT + "🧪️tests/📋️policy-commands-and-breach-fixtures/🐹️.go", CLIENT + "🧪️tests/🔗️id-uri-conversions/🐹️.go", CLIENT + "🧪️tests/🗺️territory-and-system-policy/🐹️.go"):
        clean_test(name)
    for name in ("📜️statutes/🧪️tests/📋️requirements-docs/🐹️.go", CLIENT + "🧪️tests/📏️requirements-and-docs-breach/🐹️.go"):
        for title in ("hasImplementationSyntax detects backticks", "hasImplementationSyntax detects function calls", "requirementsPolicy detects implementation syntax in header Requirements",
                      "requirementsPolicy clean requirements no breach", "requirementsPolicy detects implementation syntax in section requirements", "BreachCodeRequirementsSyntax in breach info table"):
            drop_subtest(name, title)
    section_docs = "📜️statutes/🧪️tests/📘️section-docs/🐹️.go"
    for name in (section_docs, CLIENT + "🧪️tests/📝️section-definition-doc-policies/🐹️.go"):
        drop_function(name, "TestDefinitionMissingSummaryAndRequirements")
        drop_function(name, "TestDefinitionWithSummaryAndRequirements")
    add_imports(section_docs, ("json", "encoding/json"), ("fmt", "fmt"), ("slices", "slices"))
    sub(section_docs, "// #endregion 📘️Section Docs Tests", GO_TEST.lstrip("\n") + "\n// #endregion 📘️Section Docs Tests")
    if not (REPOSITORY / BASE / VECTORS).exists():
        changed[VECTORS] = vectors()


def transform_fixtures():
    for name in ("📜️statutes/🧪️tests/🧫️fixtures/🔬️unit-vectors.json", "📜️statutes/🧪️tests/🧫️fixtures/🙈️ignore-directives/🔣️vectors.json"):
        sub(name, "code/definition/missing-summary", "code/definition/missing-emoji", 0)
        sub(name, "code/definition/missing-requirements", "code/definition/missing-docs", 0)
    name = "📜️statutes/🧪️tests/🧫️fixtures/🔬️unit-vectors.json"
    rx(name, r'^ "implementationSyntax": \[.*?(?=^ "contributorLines")', "")
    sub(name, "the three text tables are", "the text tables are")
    json.loads(read(name))


def verify_applied():
    for folder in (STATUTES, MODEL, LANGUAGES, CLIENT, GRAPHQL):
        for path in (REPOSITORY / BASE / folder).rglob("*.go"):
            text = path.read_text(encoding="utf-8")
            left = [token for token in (*DROPPED, *DROPPED_IDS, "ExtraOrphanDefinitions", "hasImplementationSyntax", "requiresDefinitionRequirements") if re.search(rf"{re.escape(token)}(?![\w-])", text)]
            if left:
                fail(str(path.relative_to(REPOSITORY)), f"applied before, but {left} came back")


def gofmt(text):
    run = subprocess.run(["gofmt"], input=text, capture_output=True, text=True, encoding="utf-8")
    if run.returncode != 0:
        raise SystemExit("gofmt refused a patched source\n" + run.stderr)
    return run.stdout


def format_sources():
    """🧼️ Keeps every patched Go source that was formatted before formatted afterwards."""
    for name, text in list(changed.items()):
        if name.endswith(".go") and text is not None and gofmt(disk(name)) == disk(name):
            changed[name] = gofmt(text)


def go_plan(module):
    """🧩️ Asks the repository's own planner which virtual Go sources a module is composed of."""
    bun = shutil.which("bun") or next(iter(sorted(str(p) for p in Path.home().glob("Library/Caches/semio/runtimes/bun/*/bun"))), None)
    if not bun:
        raise SystemExit("no Bun found to run the Go input planner")
    planner = REPOSITORY / BASE / "📚️library/🧪️testing/🐹️go-plan/🟦️.ts"
    code = f"import {{canonicalGoPlan}} from {json.dumps(str(planner), ensure_ascii=False)}; process.stdout.write(JSON.stringify(canonicalGoPlan({json.dumps(str(REPOSITORY / BASE / module), ensure_ascii=False)})))"
    run = subprocess.run([bun, "-e", code], cwd=REPOSITORY, env=dict(os.environ, SEMIO_REPO_SELF_REINSTALL="off"), capture_output=True, text=True)
    if run.returncode != 0:
        fail(module, "the Go input planner failed\n" + run.stderr)
    return json.loads(run.stdout)


def golden():
    """🥇️ Runs the patched analyzer over the golden tree and returns the list it produces."""
    with tempfile.TemporaryDirectory() as temporary:
        folder = Path(temporary)
        patched = {}
        for index, (name, text) in enumerate(changed.items()):
            copy = folder / f"{index}.go"
            if text is not None:
                copy.write_text(text, encoding="utf-8")
            patched[str((REPOSITORY / BASE / name).resolve())] = str(copy) if text is not None else None
        replace = {virtual: patched.get(source, source) for virtual, source in go_plan(STATUTES)["sourceReplacements"].items()}
        replace = {virtual: source for virtual, source in replace.items() if source}
        adapter = disk("📜️statutes/🧪️tests/🔍️analyze-breaches/🐹️.go")
        uris = re.findall(r'"shared://([^"]+)"', re.search(r"^var goldenTree = \[\]string\{\n(.*?)^\}", adapter, re.S | re.M)[1])
        uris_literal = ", ".join(json.dumps(uri, ensure_ascii=False) for uri in sorted(uris))
        render = re.search(r'fmt\.Sprintf\("(%s\|[^"]*)", (breach\.ID[^\n]*)\)\n', adapter)
        harness = f'''package statutes

import (
	"encoding/json"
	"fmt"
	"os"
	"path/filepath"
	"testing"

	model "github.com/usalu/semio/repo/model"
	workspace "github.com/usalu/semio/repo/workspace"
)

func TestDropStatutesGolden(t *testing.T) {{
	workspace.SetRootDir(t.TempDir())
	files := []SourceFile{{}}
	for _, name := range []string{{{uris_literal}}} {{
		content, err := os.ReadFile(filepath.Join(os.Getenv("DROP_FIXTURES"), name))
		if err != nil {{
			t.Fatal(err)
		}}
		files = append(files, SourceFile{{Path: name, Content: string(content)}})
	}}
	rows := []string{{}}
	for _, breach := range Analyze(NewSourceSet(files)) {{
		var statutes = struct{{ IsAutofixable func(model.Statute) bool }}{{IsAutofixable}}
		rows = append(rows, fmt.Sprintf("{render[1]}", {render[2]}))
	}}
	data, err := json.Marshal(rows)
	if err != nil {{
		t.Fatal(err)
	}}
	if err := os.WriteFile(os.Getenv("DROP_GOLDEN"), data, 0o644); err != nil {{
		t.Fatal(err)
	}}
}}
'''
        (folder / "harness.go").write_text(harness, encoding="utf-8")
        replace[str(REPOSITORY / BASE / STATUTES / "zz_drop_statutes_golden_test.go")] = str(folder / "harness.go")
        (folder / "overlay.json").write_text(json.dumps({"Replace": replace}), encoding="utf-8")
        environment = dict(os.environ, GOPROXY="off", GOTOOLCHAIN="local", GOSUMDB="off", GOFLAGS="", DROP_GOLDEN=str(folder / "golden.json"),
                           DROP_FIXTURES=str(REPOSITORY / BASE / "📜️statutes/🧪️tests/🧫️fixtures"))
        run = subprocess.run(["go", "test", "-count=1", "-p=2", "-overlay", str(folder / "overlay.json"), "-run", "^TestDropStatutesGolden$", "."],
                             cwd=REPOSITORY / BASE / STATUTES, env=environment, capture_output=True, text=True)
        if run.returncode != 0:
            fail(GOLDEN, "the patched analyzer did not run\n" + run.stdout + run.stderr)
        rows = json.loads((folder / "golden.json").read_text(encoding="utf-8"))
    return json.dumps({"breachs": rows}, ensure_ascii=False, indent=2) + "\n"


if f"const {NEW} " in disk(MODEL + "⚖️statutes/🐹️.go"):
    verify_applied()
else:
    transform_sources()
    transform_tests()
    transform_fixtures()
    drop_unused_imports()
    format_sources()
    for name, text in changed.items():
        if name.endswith(".go") and text is not None:
            left = [constant for constant in DROPPED if re.search(rf"\b{constant}\b", text)]
            if left:
                fail(name, f"still mentions {left}")
expected = golden()
if expected != disk(GOLDEN):
    changed[GOLDEN] = expected

print(("changed " if TARGET else "would change ") + f"{len(changed)} files")
ordered = sorted(changed, key=lambda name: name == MODEL + "⚖️statutes/🐹️.go")
for name in ordered:
    text = changed[name]
    print(f"  {'delete ' if text is None else ''}{BASE}{name}")
    if TARGET:
        path = TARGET / BASE / name
        if text is None:
            path.unlink(missing_ok=True)
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
