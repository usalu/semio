#!/usr/bin/env python3
import json, re, shutil, subprocess, sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[7]
STAGE = Path(__file__).resolve().parent / "🗑️generated" / "m"
AGG = "semio-s-artifact-stdio-semio"
AGG_RS = "semio_s_artifact_stdio_semio"
SEMIO = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/"
SUBSETS = SEMIO + "🏅️standards/🔖️v1/🪆️subsets/"
OUTSIDE_CODE = "plugin.document-load.member-outside-roster"
OUTSIDE_EN = "Part {ordinal} of the document holds {subset} content this app cannot open, so the document was not loaded here. Open it with the app for that content."
OUTSIDE_DE = "Teil {ordinal} des Dokuments enthält {subset}-Inhalt, den diese App nicht öffnen kann, daher wurde das Dokument hier nicht geladen. Öffne es mit der App für diesen Inhalt."
STORE = "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/"
PLUGIN = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/"
KERNEL = "🧰️framework/🔨️modules/🎠️kernel/"
DECLARATION = STORE + "🧩️composition/🚪️open/📜️history/🏭️factory/🦀️.rs"
MACRO = STORE + "🎲️space-members-macro/🦀️.rs"
DRIVE = PLUGIN + "🗃️document/🔁️store-replacement-admission-and-member-drive/🦀️.rs"
DECL = PLUGIN + "📜️declaration/🧩️app/🗂️natural-file-and-media-artifacts/🦀️.rs"
HISTORY = KERNEL + "📜️history/🦀️.rs"
LABELS = KERNEL + "🏷️notice-labels/🟦️.ts"
NOTICES = KERNEL + "🧪️tests/🧫️fixtures/🧫️framework-notices/🔣️.json"
NOTICES_LAW = KERNEL + "🧪️tests/🧪️framework-notices/🦀️.rs"
HOST = "🧰️framework/🔨️modules/🧾️app-channel/🗃️archive-load-host/🟦️.ts"
ROSTER_SCHEMA = STORE + "🎲️space-members-macro/🧬️roster/🔣️.json"
LAW = STORE + "🎲️space-members-macro/🧪️rosters/"
HUB = "🌎️hub/Cargo.toml"
OWNERS = "📋️build-owners.json"
SCHEMA_ID = "https://json.schemas.assets.semio-tech.com/framework/os/store/member-roster/schema.json"

MEMBERS = {
    "Brep": ("brep", "🧊️brep"),
    "Drawing": ("drawing", "🖊️drawing"),
    "Flow": ("flow", "🌊️flow"),
    "Image": ("image", "🖼️image"),
    "Mesh": ("mesh", "🔺️mesh"),
    "Model": ("model", "🏛️model"),
}

ROSTERS = {
    "raster": {"artifact": "✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/", "package": "semio-s-artifact-raster-raster-members", "enum": "RasterSemioMembers", "consumer": "s.raster.raster", "label": "raster", "emoji": "🫂", "variants": ["Drawing", "Image"], "hub": "🌎️hub/🧩️compositions/🖨️raster/"},
    "cad": {"artifact": "✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/", "package": "semio-s-artifact-cad-cad-members", "enum": "CadSemioMembers", "consumer": "s.cad.cad", "label": "cad", "emoji": "🪢", "variants": ["Brep", "Drawing", "Mesh", "Model"], "hub": "🌎️hub/🧩️compositions/📐️cad/"},
    "process": {"artifact": "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/", "package": "semio-s-artifact-process-process3d-members", "enum": "Process3dSemioMembers", "consumer": "s.process.process3d", "label": "process3d", "emoji": "🧷", "variants": ["Brep", "Flow"], "hub": "🌎️hub/🧩️compositions/🏭️process/"},
}
ANY = "🏅️standards/🔖️1/🪆️subsets/✳️any/👥️members/"


def crate(package):
    return package.replace("-", "_")


def member_package(variant):
    return f"semio-s-artifact-stdio-semio-{MEMBERS[variant][0]}-member"


def member_dir(variant):
    return SUBSETS + MEMBERS[variant][1] + "/👥️member/📦️packages/🦀️rust"


def sub(text, old, new, count=1):
    assert text.count(old) == count, (text.count(old), old[:120])
    return text.replace(old, new)


def emoji(raw):
    return raw.replace(chr(0xfe0f), "") + chr(0xfe0f)


def roster_dir(key):
    return ROSTERS[key]["artifact"] + ANY


def rs_files(directory):
    return sorted(str(p.relative_to(ROOT)) for p in (ROOT / directory).rglob("*.rs") if ".git" not in p.parts and "target" not in p.parts)


PATH_ATTR = re.compile(r'((?:#\[[^\]]*\]\s*)*)#\[path\s*=\s*"([^"]+)"\]\s*((?:#\[[^\]]*\]\s*)*)(?:pub(?:\([^)]*\))?\s+)?mod\s+\w+\s*[;{]')


def walk(read, start, test=False, seen=None):
    seen = {} if seen is None else seen
    if start in seen and (seen[start] is False or test):
        return seen
    seen[start] = test if start not in seen else (seen[start] and test)
    text = read(start)
    if text is None:
        return seen
    base = Path(start).parent
    for match in PATH_ATTR.finditer(text):
        attrs = match.group(1) + match.group(3)
        target = str((base / match.group(2)).as_posix())
        target = str(Path(*[part for part in Path(target).parts]))
        resolved = Path(ROOT / target).resolve()
        try:
            rel = str(resolved.relative_to(ROOT))
        except ValueError:
            continue
        if resolved.is_dir():
            continue
        walk(read, rel, test or "cfg(test)" in attrs or "🧪️" in rel, seen)
    return seen


def manifest_walk(read, manifest):
    text = read(manifest)
    seen = walk(read, manifest_lib(read, manifest))
    for target in re.findall(r'^\[\[(?:test|bench|example)\]\][^\[]*?^path\s*=\s*"([^"]+)"', text, re.M | re.S):
        walk(read, str((ROOT / Path(manifest).parent / target).resolve().relative_to(ROOT)), True, seen)
    return seen


def manifest_lib(read, manifest):
    text = read(manifest)
    match = re.search(r'^\[lib\][^\[]*?^path\s*=\s*"([^"]+)"', text, re.M | re.S)
    lib = match.group(1) if match else "src/lib.rs"
    return str((ROOT / Path(manifest).parent / lib).resolve().relative_to(ROOT))


def sections(text):
    rows, current = [], None
    for index, line in enumerate(text.split("\n")):
        header = re.match(r"^\[([^\]]+)\]\s*$", line)
        if header:
            current = header.group(1)
        rows.append((index, current, line))
    return rows


def dependency_section(text, package):
    for _, section, line in sections(text):
        if re.match(rf"^{re.escape(package)}\s*=", line):
            return section
    return None


def drop_dependency(text, package):
    lines = text.split("\n")
    kept = [line for line in lines if not re.match(rf"^{re.escape(package)}\s*=", line)]
    assert len(kept) == len(lines) - 1, (package, len(lines) - len(kept))
    return "\n".join(kept)


def add_dependency(text, section, line):
    key = line.split("=")[0].strip()
    lines = text.split("\n")
    if any(re.match(rf"^{re.escape(key)}\s*=", row) for row in lines):
        return text
    header = next((i for i, row in enumerate(lines) if row.strip() == f"[{section}]"), None)
    if header is None:
        body = text.rstrip("\n")
        return body + f"\n\n[{section}]\n{line}\n"
    end = header + 1
    while end < len(lines) and not lines[end].startswith("["):
        end += 1
    entries = [i for i in range(header + 1, end) if re.match(r"^[A-Za-z0-9_-]+\s*=", lines[i])]
    at = next((i for i in entries if lines[i].split("=")[0].strip() > key), (entries[-1] + 1) if entries else header + 1)
    lines.insert(at, line)
    return "\n".join(lines)


def workspace_member(text, member):
    match = re.search(r"^members = \[\n(.*?)^\]", text, re.M | re.S)
    rows = match.group(1).split("\n")[:-1]
    entry = f'    "{member}",'
    if entry in rows:
        return text
    at = next((i for i, row in enumerate(rows) if row.strip().rstrip(",").strip('"') > member), len(rows))
    rows.insert(at, entry)
    return text[:match.start(1)] + "\n".join(rows) + "\n" + text[match.end(1):]


def workspace_dependency(text, name, path):
    if f"[workspace.dependencies.{name}]" in text:
        return text
    lines = text.split("\n")
    heads = [i for i, row in enumerate(lines) if row.startswith("[workspace.dependencies.")]
    at = next((i for i in heads if lines[i][len("[workspace.dependencies."):-1] > name), None)
    block = [f"[workspace.dependencies.{name}]", f'path = "{path}"', ""]
    if at is None:
        last = heads[-1]
        end = last + 1
        while end < len(lines) and not lines[end].startswith("["):
            end += 1
        while end > last + 1 and lines[end - 1] == "":
            end -= 1
        lines[end:end] = [""] + block[:2]
    else:
        lines[at:at] = block
    return "\n".join(lines)


def tidy_tables(original, text):
    text = re.sub(r"\n+(\[workspace\.dependencies\.)", r"\n\n\1", text)
    return re.sub(r"\n{3,}", "\n\n", text)


def hub_dependency(text, name, path):
    line = f'{name} = {{ path = "{path}" }}'
    if line in text:
        return text
    lines = text.split("\n")
    rows = [i for i, row in enumerate(lines) if re.match(r"^semio-s-artifact-[A-Za-z0-9_-]+\s*=\s*\{\s*path", row)]
    at = next((i for i in rows if lines[i].split("=")[0].strip() > name), rows[-1] + 1)
    lines.insert(at, line)
    return "\n".join(lines)


def roster_rs(key):
    roster = ROSTERS[key]
    enum, label = roster["enum"], roster["label"]
    rows = "\n".join(f"        {variant}(semio_s_artifact_stdio_semio_{MEMBERS[variant][0]}_member::Semio{variant}Member)," for variant in roster["variants"])
    text = f'''//! {emoji(roster["emoji"])} The closed Semio member roster of `{roster["consumer"]}` documents: exactly the subsets a {label} document composes, each opened by its own subset member crate, declared in `🔣️.json` (`{SCHEMA_ID}`). A member outside it is refused at admission under `{OUTSIDE_CODE}` and opens in the component that owns its kind, so the {label} component never links the whole `{AGG}` aggregator.
//! @see ../../../../../../../../🗄️stdio/🗿️artifacts/🧿️semio/🦀️.rs

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;

/// 📜️ The roster declaration this enum is written from; the roster law checks both agree.
pub const ROSTER_DECLARATION: &str = include_str!("🔣️.json");

dsl::space_member_groups! {{
    pub enum {enum}, {enum}Open {{
{rows}
    }}
}}
'''
    if "Model" in roster["variants"]:
        text += f'''
/// 📑️ History schema of the exact registered Model member envelope.
pub const LOCAL_MODEL_MEMBER_SCHEMA: &str = <semio_s_artifact_stdio_semio_model_member::SemioModelMember as dsl::MemberFactory>::OPEN_DECLARATIONS[0].schema;

/// 📏️ Quotes the Store's exact Model branch and its enclosing {label} roster slot.
pub fn local_model_member_demands(
    _: &dsl::os_store::member_open::MemberGenesisSourceAdmission<semio_s_artifact_stdio_semio_model::schema::snapshot::SemioModelSnapshot>,
) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {{
    semio_s_artifact_stdio_semio_model_member::local_model_open_demands::<{enum}Open>()
}}

/// 🌱️ Selects the Model branch of the {label} member roster for a sealed local genesis.
pub fn start_local_model_member(
    admission: &mut dsl::os_store::member_open::MemberGenesisSourceAdmission<semio_s_artifact_stdio_semio_model::schema::snapshot::SemioModelSnapshot>,
    output: &mut Option<{enum}Open>,
    cx: &mut semio_framework_job::StepContext<'_>,
) -> Result<bool, semio_framework_job::OriginalTurnFailure> {{
    let parent = cx.original_source_parent()?;
    semio_s_artifact_stdio_semio_model_member::start_local_model(admission, output, cx, parent, {enum}Open::Model)
}}
'''
    text += '''
#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
'''
    return text


def roster_test(key):
    roster = ROSTERS[key]
    subsets = ", ".join(f'"{MEMBERS[v][0]}"' for v in roster["variants"])
    outsiders = [name for name in ("video", "audio", "table") if name not in [MEMBERS[v][0] for v in roster["variants"]]][:2]
    return f'''use super::*;
use semio_os_kernel::MemberFactory;

const SUBSETS: &[&str] = &[{subsets}];

/// 🧪️ The roster opens exactly its declared `s.stdio.semio` v1 subsets, in declaration order, and every subset is named once in its declaration.
#[test]
fn the_roster_opens_exactly_its_declared_subsets() {{
    let rows: Vec<(&str, &str, &str)> = {roster["enum"]}::OPEN_DECLARATIONS.iter().map(|row| (row.kind, row.standard, row.subset)).collect();
    assert_eq!(rows, SUBSETS.iter().map(|subset| ("s.stdio.semio", "v1", *subset)).collect::<Vec<_>>());
    for subset in SUBSETS {{
        assert_eq!(ROSTER_DECLARATION.matches(&format!("\\"subset\\": \\"{{subset}}\\"")).count(), 1, "{{subset}}");
    }}
    for outsider in [{", ".join(f'"{o}"' for o in outsiders)}] {{
        assert!(!rows.iter().any(|row| row.2 == outsider), "{{outsider}} stays outside the {roster["label"]} roster");
    }}
}}
'''


def roster_json(key):
    roster = ROSTERS[key]
    return json.dumps({"$schema": SCHEMA_ID, "version": 1, "roster": roster["enum"], "consumer": roster["consumer"], "artifactKind": "s.stdio.semio", "standard": "v1", "members": [{"variant": v, "subset": MEMBERS[v][0], "package": member_package(v)} for v in roster["variants"]], "outside": {"code": OUTSIDE_CODE, "route": "on-artifact-kind"}}, ensure_ascii=False, indent=2) + "\n"


def roster_toml(key):
    roster = ROSTERS[key]
    deps = {"semio-framework-artifact-reference", "semio-framework-job", "semio-framework-value", "semio-os-kernel"} | {member_package(v) for v in roster["variants"]}
    if "Model" in roster["variants"]:
        deps.add("semio-s-artifact-stdio-semio-model")
    lines = "\n".join(f"{name} = {{ workspace = true }}" for name in sorted(deps))
    return f'''[package]
workspace = "../../../../../../.."
name = "{roster["package"]}"
version.workspace = true
edition.workspace = true
rust-version.workspace = true
description = "Closed Semio member roster of {roster["label"]} documents"

[package.metadata.semio]
role = "library"

[lints]
workspace = true

[lib]
path = "../../🦀️.rs"

[dependencies]
{lines}
''', sorted(deps)


SCHEMA = {
    "$schema": "http://json-schema.org/draft-07/schema#",
    "$id": SCHEMA_ID,
    "title": "Member Roster",
    "description": "EN: The closed member roster of one consuming artifact: the exact subsets of one composable artifact its documents may own, each opened by its own member package; a member outside the roster is refused at admission under the named code and routed to the owner of its kind (`on-artifact-kind:<kind>`). DE: Die geschlossene Mitgliederliste eines nutzenden Artefakts: genau die Teilmengen eines zusammensetzbaren Artefakts, die seine Dokumente besitzen dürfen, jede durch ihr eigenes Mitgliedspaket geöffnet; ein Mitglied außerhalb wird bei der Zulassung unter dem genannten Code abgelehnt und zum Besitzer seiner Art geleitet (`on-artifact-kind:<kind>`).",
    "type": "object",
    "additionalProperties": False,
    "required": ["$schema", "version", "roster", "consumer", "artifactKind", "standard", "members", "outside"],
    "properties": {
        "$schema": {"const": SCHEMA_ID},
        "version": {"const": 1},
        "roster": {"type": "string", "pattern": "^[A-Z][A-Za-z0-9]*Members$"},
        "consumer": {"type": "string", "pattern": "^s\\.[a-z0-9]+\\.[a-z0-9]+$"},
        "artifactKind": {"type": "string", "pattern": "^s\\.[a-z0-9]+\\.[a-z0-9]+$"},
        "standard": {"type": "string", "minLength": 1},
        "members": {
            "type": "array", "minItems": 1, "uniqueItems": True,
            "items": {"type": "object", "additionalProperties": False, "required": ["variant", "subset", "package"], "properties": {"variant": {"type": "string", "pattern": "^[A-Z][A-Za-z0-9]*$"}, "subset": {"type": "string", "pattern": "^[a-z][a-z0-9-]*$"}, "package": {"type": "string", "pattern": "^semio-s-artifact-[a-z0-9-]+-member$"}}},
        },
        "outside": {"type": "object", "additionalProperties": False, "required": ["code", "route"], "properties": {"code": {"const": OUTSIDE_CODE}, "route": {"const": "on-artifact-kind"}}},
    },
}


def law_fixture(consumers):
    return json.dumps({
        "outsideCode": OUTSIDE_CODE,
        "aggregator": AGG,
        "rosters": [{"key": key, "declaration": roster_dir(key) + "🔣️.json", "source": roster_dir(key) + "🦀️.rs", "package": ROSTERS[key]["package"], "subsets": [MEMBERS[v][0] for v in ROSTERS[key]["variants"]], "consumers": consumers[key]} for key in ROSTERS],
        "routes": [
            {"name": "a member outside the roster routes to the owner of its kind", "fault": {"code": OUTSIDE_CODE, "params": {"ordinal": "2", "kind": "s.stdio.semio", "standard": "v1", "subset": "video"}}, "route": "on-artifact-kind:s.stdio.semio"},
            {"name": "another load refusal names no route", "fault": {"code": "plugin.document-load.failed", "params": {}}, "route": None},
            {"name": "a refusal without its kind names no route", "fault": {"code": OUTSIDE_CODE, "params": {"ordinal": "2"}}, "route": None},
            {"name": "an empty kind names no route", "fault": {"code": OUTSIDE_CODE, "params": {"ordinal": "1", "kind": ""}}, "route": None},
        ],
    }, ensure_ascii=False, indent=2) + "\n"


LAW_TS = '''/** 🧭️ Member roster law (option M of `hub-component-carve-plan-2026-12-05.md`): every per-consumer Semio member roster is declared in
 * a `👥️members/🔣️.json` Ajv validates against `🧬️roster/🔣️.json`, its Rust enum names exactly the declared variants and member
 * packages in order, its crate depends on exactly those member packages, no consumer of the roster still links the whole
 * `semio-s-artifact-stdio-semio` aggregator in its production dependencies, the outside-roster refusal is labelled in both locales
 * by the kernel, and {@link documentArchiveMemberRoute} routes exactly that refusal to the owner of the member's kind. The stdlib
 * Python oracle `🐍️.py` computes the same verdicts independently from the same fixture. */
import { expect, test } from "bun:test";
import Ajv from "ajv";
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { requireTestToolV1 } from "../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import { documentArchiveMemberRoute } from "../../../../../../🔨️modules/🧾️app-channel/🗃️archive-load-host/🟦️.ts";
import { FRAMEWORK_FAULT_NOTICE_LABELS } from "../../../../../../🔨️modules/🎠️kernel/🏷️notice-labels/🟦️.ts";
import schema from "../🧬️roster/🔣️.json" with { type: "json" };
import fixture from "./🔣️.json" with { type: "json" };

type Verdict = { readonly key: string; readonly variants: readonly string[]; readonly packages: readonly string[]; readonly crateMembers: readonly string[]; readonly aggregatorConsumers: readonly string[]; readonly rosterConsumers: readonly string[] };
const checkout = join(import.meta.dir, "../../../../../../..");
const read = (path: string): string => readFileSync(join(checkout, path), "utf8");
const validate = new Ajv({ strict: true, allErrors: true }).compile(schema);
const oracle = JSON.parse((() => { const result = spawnSync(requireTestToolV1("python"), ["-I", join(import.meta.dir, "🐍️.py"), checkout, join(import.meta.dir, "🔣️.json")], { encoding: "utf8" }); if (result.status !== 0) throw Error(result.stderr || "roster oracle failed"); return result.stdout; })()) as { readonly rosters: readonly Verdict[]; readonly routes: readonly (string | null)[] };

/** 📦️ The `[dependencies]` package names of one Cargo manifest, without its dev or build tables. */
function production(manifest: string): readonly string[] {
  const names: string[] = [];
  let section = "";
  for (const line of read(manifest).split("\\n")) {
    const header = /^\\[([^\\]]+)\\]\\s*$/u.exec(line);
    if (header) { section = header[1]!; continue; }
    const entry = /^([A-Za-z0-9_-]+)\\s*=/u.exec(line);
    if (entry && (section === "dependencies" || /^target\\..*\\.dependencies$/u.test(section))) names.push(entry[1]!);
  }
  return names;
}

function verdict(row: (typeof fixture.rosters)[number]): Verdict {
  const declaration = JSON.parse(read(row.declaration)) as { readonly members: readonly { readonly variant: string; readonly package: string }[] };
  expect(validate(declaration), JSON.stringify(validate.errors)).toBe(true);
  const source = read(row.source);
  const body = /space_member_groups!\\s*\\{\\s*pub enum (\\w+), (\\w+)Open \\{([^}]*)\\}/u.exec(source)!;
  const variants = [...body[3]!.matchAll(/(\\w+)\\((\\w+)::\\w+\\)/gu)];
  const crate = join(dirname(row.source), "📦️packages/🦀️rust/Cargo.toml");
  return {
    key: row.key,
    variants: variants.map((match) => match[1]!),
    packages: variants.map((match) => match[2]!.replaceAll("_", "-")),
    crateMembers: production(crate).filter((name) => name.endsWith("-member")),
    aggregatorConsumers: row.consumers.filter((manifest) => production(manifest).includes(fixture.aggregator)),
    rosterConsumers: row.consumers.filter((manifest) => production(manifest).includes(row.package)),
  };
}

test("every roster declaration, enum and crate agree, and no consumer links the aggregator", () => {
  const verdicts = fixture.rosters.map(verdict);
  fixture.rosters.forEach((row, index) => {
    const declared = (JSON.parse(read(row.declaration)) as { readonly members: readonly { readonly variant: string; readonly subset: string; readonly package: string }[] }).members;
    expect(declared.map((member) => member.subset)).toEqual(row.subsets);
    expect(verdicts[index]!.variants).toEqual(declared.map((member) => member.variant));
    expect(verdicts[index]!.packages).toEqual(declared.map((member) => member.package));
    expect([...verdicts[index]!.crateMembers].sort()).toEqual(declared.map((member) => member.package).sort());
    expect(verdicts[index]!.aggregatorConsumers).toEqual([]);
    expect(verdicts[index]!.rosterConsumers).toEqual(row.consumers);
  });
  expect(verdicts).toEqual(oracle.rosters);
});

test("a hostile roster declaration is refused", () => {
  const good = JSON.parse(read(fixture.rosters[0]!.declaration));
  for (const hostile of [{ ...good, members: [] }, { ...good, outside: { code: "plugin.document-load.failed", route: "on-artifact-kind" } }, { ...good, extra: true }, { ...good, members: [{ variant: "Image", subset: "image", package: "semio-s-artifact-stdio-semio" }] }]) expect(validate(hostile)).toBe(false);
});

test("the outside-roster refusal is labelled in both locales and routes only itself to the owner of the member's kind", () => {
  const label = FRAMEWORK_FAULT_NOTICE_LABELS.find((row) => row.code === fixture.outsideCode);
  expect(label?.en).toContain("{ordinal}");
  expect(label?.de).toContain("{subset}");
  const routes = fixture.routes.map((row) => documentArchiveMemberRoute({ origin: "framework", code: row.fault.code, severity: "error", message: "", scope: "global", params: row.fault.params, retryable: false } as never));
  expect(routes).toEqual(fixture.routes.map((row) => row.route));
  expect(routes).toEqual(oracle.routes);
});
'''

LAW_PY = '''import json, re, sys
from pathlib import Path


def production(text):
    names, section = [], ""
    for line in text.split("\\n"):
        header = re.match(r"^\\[([^\\]]+)\\]\\s*$", line)
        if header:
            section = header.group(1)
            continue
        entry = re.match(r"^([A-Za-z0-9_-]+)\\s*=", line)
        if entry and (section == "dependencies" or re.match(r"^target\\..*\\.dependencies$", section)):
            names.append(entry.group(1))
    return names


def verdict(checkout, row, aggregator):
    read = lambda path: (checkout / path).read_text(encoding="utf-8")
    source = read(row["source"])
    body = re.search(r"space_member_groups!\\s*\\{\\s*pub enum (\\w+), (\\w+)Open \\{([^}]*)\\}", source)
    variants = re.findall(r"(\\w+)\\((\\w+)::\\w+\\)", body.group(3))
    crate = str(Path(row["source"]).parent / "📦️packages/🦀️rust/Cargo.toml")
    return {
        "key": row["key"],
        "variants": [variant for variant, _ in variants],
        "packages": [path.replace("_", "-") for _, path in variants],
        "crateMembers": [name for name in production(read(crate)) if name.endswith("-member")],
        "aggregatorConsumers": [manifest for manifest in row["consumers"] if aggregator in production(read(manifest))],
        "rosterConsumers": [manifest for manifest in row["consumers"] if row["package"] in production(read(manifest))],
    }


def route(fixture, fault):
    kind = fault.get("params", {}).get("kind") if fault["code"] == fixture["outsideCode"] else None
    return f"on-artifact-kind:{kind}" if isinstance(kind, str) and kind else None


def main():
    checkout, fixture = Path(sys.argv[1]), json.loads(Path(sys.argv[2]).read_text(encoding="utf-8"))
    print(json.dumps({"rosters": [verdict(checkout, row, fixture["aggregator"]) for row in fixture["rosters"]], "routes": [route(fixture, row["fault"]) for row in fixture["routes"]]}, ensure_ascii=False))


main()
'''


def build(read):
    out = {}
    get = lambda rel: out.get(rel, read(rel))

    text = get(DECLARATION)
    out[DECLARATION] = sub(text, "    pub maximum_history_allocation_bytes:usize,\n}\n", "    pub maximum_history_allocation_bytes:usize,\n}\n\nimpl MemberOpenDeclaration {\n    /// 🧭️ Whether this row names the exact dialect: a closed roster opens a dialect only through the row that names it, and refuses every other one.\n    pub fn names(&self, dialect: &semio_framework_artifact_reference::ArtifactDialect) -> bool {\n        self.kind == dialect.artifact_kind.as_str() && self.standard == dialect.standard.as_str() && self.subset == dialect.subset.as_str()\n    }\n}\n")

    text = get(MACRO)
    out[MACRO] = sub(text, "        <$group as $crate::os_store::MemberFactory>::OPEN_DECLARATIONS.iter().any(|declaration| declaration.kind == $dialect.artifact_kind.as_str() && declaration.standard == $dialect.standard.as_str() && declaration.subset == $dialect.subset.as_str())\n", "        <$group as $crate::os_store::MemberFactory>::OPEN_DECLARATIONS.iter().any(|declaration| declaration.names($dialect))\n")

    text = get(DRIVE)
    out[DRIVE] = sub(text, '''        let Some(registry) = self.member_ingress.as_mut() else {
            return Err((plugin_sdk_fault("owned document member ingress registry has not been initialized"), ingress));
        };
        registry.admit(ingress)''', '''        let Some(registry) = self.member_ingress.as_mut() else {
            return Err((plugin_sdk_fault("owned document member ingress registry has not been initialized"), ingress));
        };
        if let Some((ordinal, reference, _)) = ingress.identity.as_ref() {
            if !M::OPEN_DECLARATIONS.iter().any(|declaration| declaration.names(&reference.dialect)) {
                let fault = semio_plugin_decl_app::document_load_member_outside_roster_fault(*ordinal, reference.dialect.artifact_kind.as_str(), reference.dialect.standard.as_str(), reference.dialect.subset.as_str());
                return Err((fault, ingress));
            }
        }
        registry.admit(ingress)''')

    text = get(DECL)
    text = sub(text, 'pub const DOCUMENT_LOAD_MEMBER_INVALID_CODE: &str = "plugin.document-load.member-invalid";\n', f'pub const DOCUMENT_LOAD_MEMBER_INVALID_CODE: &str = "plugin.document-load.member-invalid";\n\npub const DOCUMENT_LOAD_MEMBER_OUTSIDE_ROSTER_CODE: &str = "{OUTSIDE_CODE}";\n')
    text = sub(text, '''pub fn document_load_fault(code: &'static str, message: impl Into<String>) -> Fault {
    Fault::new(FaultOrigin::Framework, FaultCode::new(code), message)
}
''', '''pub fn document_load_fault(code: &'static str, message: impl Into<String>) -> Fault {
    Fault::new(FaultOrigin::Framework, FaultCode::new(code), message)
}

/// 🧭️ The refusal of a member whose dialect lies outside the app's closed member roster: its `ordinal`, `kind`, `standard` and
/// `subset` are the notice parameters, and `kind` is what the host routes the member by (`on-artifact-kind:<kind>`).
pub fn document_load_member_outside_roster_fault(ordinal: usize, kind: &str, standard: &str, subset: &str) -> Fault {
    document_load_fault(DOCUMENT_LOAD_MEMBER_OUTSIDE_ROSTER_CODE, format!("member {ordinal} of dialect {kind}/{standard}/{subset} lies outside the app's member roster")).with_param("ordinal", ordinal.to_string()).with_param("kind", kind).with_param("standard", standard).with_param("subset", subset)
}
''')
    out[DECL] = text

    after = '    ("plugin.document-load.member-invalid", "Part {ordinal} of the document is damaged, so the document was not loaded.", "Teil {ordinal} des Dokuments ist beschädigt, daher wurde das Dokument nicht geladen."),\n'
    out[HISTORY] = sub(get(HISTORY), after, after + f'    ("{OUTSIDE_CODE}", "{OUTSIDE_EN}", "{OUTSIDE_DE}"),\n')

    after = '  { code: "plugin.document-load.member-invalid", en: "Part {ordinal} of the document is damaged, so the document was not loaded.", de: "Teil {ordinal} des Dokuments ist beschädigt, daher wurde das Dokument nicht geladen." },\n'
    out[LABELS] = sub(get(LABELS), after, after + f'  {{ code: "{OUTSIDE_CODE}", en: "{OUTSIDE_EN}", de: "{OUTSIDE_DE}" }},\n')

    after = '''      "code": "plugin.document-load.member-invalid",
      "en": "Part {ordinal} of the document is damaged, so the document was not loaded.",
      "de": "Teil {ordinal} des Dokuments ist beschädigt, daher wurde das Dokument nicht geladen."
    },
'''
    out[NOTICES] = sub(get(NOTICES), after, after + f'''    {{
      "code": "{OUTSIDE_CODE}",
      "en": "{OUTSIDE_EN}",
      "de": "{OUTSIDE_DE}"
    }},
''')

    out[NOTICES_LAW] = get(NOTICES_LAW).rstrip("\n") + f'''

/// 🧭️ LAW (M-ROSTER): a member outside the app's closed member roster is refused under `{OUTSIDE_CODE}`; its notice names
/// the part and its subset in both locales and never shows an unfilled placeholder.
#[test]
fn a_member_outside_the_roster_names_its_part_and_subset_in_both_locales() {{
    let fault = Fault::new(FaultOrigin::Framework, "{OUTSIDE_CODE}".to_string(), "member outside the roster").with_param("ordinal", "2").with_param("kind", "s.stdio.semio").with_param("standard", "v1").with_param("subset", "video");
    for locale in [semio_ui_locale::Locale::En, semio_ui_locale::Locale::De] {{
        let notice = fault_notice(&fault, &[], semio_ui_locale::Terminology::Native, locale).expect("an outside-roster refusal always earns its notice");
        assert!(notice.text.contains('2') && notice.text.contains("video") && !notice.text.contains("{{ordinal}}") && !notice.text.contains("{{subset}}"), "{{}}", notice.text);
    }}
}}
'''

    anchor = 'export const DOCUMENT_ARCHIVE_UNMERGEABLE_CODES: readonly string[] = ["plugin.document-load.other-document", "plugin.document-load.members-differ"];\n'
    out[HOST] = sub(get(HOST), anchor, anchor + f'''
/** 🧭️ The guest's refusal of a member outside its closed member roster (twin of `DOCUMENT_LOAD_MEMBER_OUTSIDE_ROSTER_CODE`,
 * `🔨️modules/🔌️plugin/📜️declaration/🧩️app/🗂️natural-file-and-media-artifacts/🦀️.rs`). */
export const DOCUMENT_ARCHIVE_MEMBER_OUTSIDE_ROSTER_CODE = "{OUTSIDE_CODE}";

/** 🧭️ The activation that opens a member the app refused as outside its roster: the owner of the member's artifact kind
 * (`on-artifact-kind:<kind>`, the spelling of `ActivationReason`), or `null` for every other fault. */
export function documentArchiveMemberRoute(fault: Fault): `on-artifact-kind:${{string}}` | null {{
  const kind = fault.code === DOCUMENT_ARCHIVE_MEMBER_OUTSIDE_ROSTER_CODE ? fault.params?.kind : undefined;
  return typeof kind === "string" && kind.length > 0 ? `on-artifact-kind:${{kind}}` : null;
}}
''')

    out[ROSTER_SCHEMA] = json.dumps(SCHEMA, ensure_ascii=False, indent=2) + "\n"

    consumers = {}
    owners = json.loads(get(OWNERS))
    hub = get(HUB)
    for key, roster in ROSTERS.items():
        directory = roster_dir(key)
        rs, json_rel, toml_rel = directory + "🦀️.rs", directory + "🔣️.json", directory + "📦️packages/🦀️rust/Cargo.toml"
        out[rs] = roster_rs(key)
        out[directory + "🧪️tests/🦀️.rs"] = roster_test(key)
        out[json_rel] = roster_json(key)
        toml, deps = roster_toml(key)
        out[toml_rel] = toml
        workspace = roster["artifact"] + "Cargo.toml"
        text = workspace_member(get(workspace), ANY + "📦️packages/🦀️rust")
        text = workspace_dependency(text, roster["package"], ANY + "📦️packages/🦀️rust")
        for variant in roster["variants"]:
            text = workspace_dependency(text, member_package(variant), "../../../🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/" + MEMBERS[variant][1] + "/👥️member/📦️packages/🦀️rust")
        for name in deps:
            assert f"[workspace.dependencies.{name}]" in text, (workspace, name)
        out[workspace] = tidy_tables(get(workspace), text)
        hub = hub_dependency(hub, roster["package"], "../" + roster["artifact"] + ANY + "📦️packages/🦀️rust")
        root = (roster["artifact"] + ANY + "📦️packages/🦀️rust")
        if not any(row["name"] == roster["package"] for row in owners["owners"]):
            anchor = next(i for i, row in enumerate(owners["owners"]) if row["root"].startswith(roster["artifact"]))
            owners["owners"].insert(anchor, {"name": roster["package"], "root": root, "manifest": root + "/Cargo.toml", "packages": []})
        consumers[key] = consumer_edits(read, get, out, key)
    out[HUB] = hub
    out[OWNERS] = json.dumps(owners, ensure_ascii=False, indent=2) + "\n"

    out[LAW + "🔣️.json"] = law_fixture(consumers)
    out[LAW + "🟦️.ts"] = LAW_TS
    out[LAW + "🐍️.py"] = LAW_PY
    return out


def consumer_edits(read, get, out, key):
    roster = ROSTERS[key]
    roster_crate = crate(roster["package"])
    enum = roster["enum"]
    scopes = [roster["artifact"], roster["hub"]]
    files = [rel for scope in scopes for rel in rs_files(scope)]
    for rel in files:
        text = get(rel)
        if AGG_RS not in text or rel.startswith(roster_dir(key)):
            continue
        new = text.replace(f"{AGG_RS}::SemioMembers", f"{roster_crate}::{enum}")
        if f"use {roster_crate}::{enum};" in new:
            new = re.sub(r"\bSemioMembers\b", enum, new)
        for name in ("LOCAL_MODEL_MEMBER_SCHEMA", "start_local_model_member", "local_model_member_demands"):
            new = new.replace(f"{AGG_RS}::{name}", f"{roster_crate}::{name}")
        register = re.search(rf"{AGG_RS}::register\(&\[([^\]]*)\]\);", new)
        if register:
            new = new.replace(register.group(0), "semio_s_artifact_stdio_semio_drawing::io::register();\n        semio_s_artifact_stdio_semio_image::io::register();\n        for conversion in &[" + register.group(1) + "] {\n            (conversion.register)();\n        }")
        assert not re.search(rf"\b{AGG_RS}\b", new), (rel, [line for line in new.split("\n") if AGG_RS in line][:3])
        if new != text:
            out[rel] = new
    manifests = sorted(str(p.relative_to(ROOT)) for scope in scopes for p in (ROOT / scope).rglob("Cargo.toml") if "target" not in p.parts)
    consumers = []
    for manifest in manifests:
        text = get(manifest)
        section = dependency_section(text, AGG)
        if section is None or manifest.startswith(roster_dir(key)):
            continue
        walked = manifest_walk(lambda rel: out.get(rel, read(rel)), manifest)
        uses_roster = {rel: test for rel, test in walked.items() if roster_crate in (out.get(rel) or read(rel) or "")}
        uses_drawing = any("semio_s_artifact_stdio_semio_drawing::io::register" in (out.get(rel) or read(rel) or "") for rel in walked)
        text = drop_dependency(text, AGG)
        if uses_roster:
            target = "dependencies" if any(not test for test in uses_roster.values()) else (section if section != "dependencies" else "dev-dependencies")
            text = add_dependency(text, target, f"{roster['package']} = {{ workspace = true }}")
            if target == "dependencies":
                consumers.append(manifest)
        if uses_drawing:
            for name in ("semio-s-artifact-stdio-semio-drawing", "semio-s-artifact-stdio-semio-image"):
                text = add_dependency(text, "dependencies", f"{name} = {{ workspace = true }}")
        out[manifest] = text
    return consumers


def verify(out, read):
    for rel in out:
        longest = len(str(STAGE / "tree" / rel))
        assert longest < 256, (longest, rel)
    for rel, text in out.items():
        if rel.endswith(".rs"):
            assert text.count("{") == text.count("}"), rel
        if rel.endswith(".json"):
            json.loads(text)
    view = lambda rel: out[rel] if rel in out else read(rel)
    for key, roster in ROSTERS.items():
        for variant in roster["variants"]:
            assert (ROOT / member_dir(variant) / "Cargo.toml").exists(), member_dir(variant)
            assert f'name = "{member_package(variant)}"' in read(member_dir(variant) + "/Cargo.toml")
        component = roster["hub"] + "🧩️component/📦️packages/🦀️rust/Cargo.toml"
        reached = closure(view, component)
        names = {package_name(view, m) for m in reached}
        assert AGG not in names, (key, sorted(m for m in reached if AGG in [d for d, _ in dependencies(view, m)]))
        assert roster["package"] in names, key
        print(f"{key}: {len(reached)} crates in the component closure, aggregator gone, roster {roster['package']} reached")
    for key, roster in ROSTERS.items():
        name = crate(roster["package"])
        users = {rel for rel, text in out.items() if rel.endswith(".rs") and name in text and not rel.startswith(roster_dir(key))}
        manifests = {rel for rel in out if rel.endswith("Cargo.toml") and re.search(rf"^{re.escape(roster['package'])}\s*=", out[rel], re.M) and not rel.startswith(roster_dir(key))}
        reached = set()
        for manifest in manifests:
            reached |= set(manifest_walk(view, manifest))
        assert users <= reached, (key, sorted(users - reached))
        print(f"{key}: {len(users)} files name the roster, all compiled by {len(manifests)} crates that depend on it")
    emojis = [emoji(r["emoji"]) for r in ROSTERS.values()]
    assert len(set(emojis)) == len(emojis)
    for e in emojis:
        for key in ROSTERS:
            for path in (ROOT / ROSTERS[key]["artifact"]).rglob("🦀️.rs"):
                text = path.read_text(encoding="utf-8")
                assert not text.startswith("//! " + e), (e, path)


def package_name(view, manifest):
    match = re.search(r'^name\s*=\s*"([^"]+)"', view(manifest), re.M)
    return match.group(1) if match else None


def workspace_of(view, manifest):
    match = re.search(r'^workspace\s*=\s*"([^"]+)"', view(manifest), re.M)
    if not match:
        return manifest
    return str((ROOT / Path(manifest).parent / match.group(1) / "Cargo.toml").resolve().relative_to(ROOT))


def workspace_paths(view, workspace):
    text = view(workspace)
    paths = {name: path for name, path in re.findall(r'^\[workspace\.dependencies\.([A-Za-z0-9_-]+)\]\s*\npath\s*=\s*"([^"]+)"', text, re.M)}
    paths.update({name: path for name, path in re.findall(r'^([A-Za-z0-9_-]+)\s*=\s*\{[^}\n]*path\s*=\s*"([^"]+)"', text, re.M)})
    return paths


def dependencies(view, manifest):
    rows, section = [], ""
    for line in view(manifest).split("\n"):
        header = re.match(r"^\[([^\]]+)\]\s*$", line)
        if header:
            section = header.group(1)
            continue
        if not (section == "dependencies" or (section.startswith("target.") and section.endswith(".dependencies") and "not(target_arch" not in section)):
            continue
        entry = re.match(r'^([A-Za-z0-9_-]+)\s*=\s*(.*)$', line)
        if not entry:
            continue
        name, spec = entry.groups()
        path = re.search(r'path\s*=\s*"([^"]+)"', spec)
        package = re.search(r'package\s*=\s*"([^"]+)"', spec)
        if path:
            rows.append((package.group(1) if package else name, str((ROOT / Path(manifest).parent / path.group(1) / "Cargo.toml").resolve().relative_to(ROOT))))
        elif "workspace = true" in spec:
            workspace = workspace_of(view, manifest)
            target = workspace_paths(view, workspace).get(name)
            if target:
                rows.append((name, str((ROOT / Path(workspace).parent / target / "Cargo.toml").resolve().relative_to(ROOT))))
    return rows


def closure(view, root):
    seen, stack = set(), [root]
    while stack:
        manifest = stack.pop()
        if manifest in seen:
            continue
        seen.add(manifest)
        for _, target in dependencies(view, manifest):
            if (ROOT / target).exists() or target in OUT_KEYS:
                stack.append(target)
    return seen


OUT_KEYS = set()


def live(rel):
    path = ROOT / rel
    return path.read_text(encoding="utf-8") if path.exists() else None


def main():
    global OUT_KEYS
    dry = "--dry" in sys.argv
    if dry:
        out = build(live)
        OUT_KEYS = set(out)
        verify(out, live)
        print(f"dry run ok: {len(out)} files")
        return
    paths = sorted(rel for rel, text in build(live).items() if (ROOT / rel).exists() and live(rel) != text)
    if STAGE.exists():
        shutil.rmtree(STAGE)
    subprocess.run(["repo", "land", "checkout", str(STAGE), *paths, "--lang=en"], cwd=ROOT, check=True)
    staged = lambda rel: (STAGE / "tree" / rel).read_text(encoding="utf-8") if (STAGE / "tree" / rel).exists() else live(rel)
    out = build(staged)
    OUT_KEYS = set(out)
    verify(out, staged)
    for rel, text in out.items():
        target = STAGE / "tree" / rel
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(text, encoding="utf-8")
    print(f"staged {len(out)} files ({len(paths)} checked out) in {STAGE}")


if __name__ == "__main__":
    main()
