#!/usr/bin/env python3
"""Regroups the flat EnergyModelMutation aggregate into one family enum per mutation crate inside the stage `eg`.

Reads the live root aggregate (never writes it), stages every touched live file through `repo land checkout`, then edits only the staged copies:
 - every `mut-*` crate library gains its family enum (`#[mutations(group, retained)]`) and the `semio_os_command` alias,
 - every `mut-*` manifest gains the native single-leaf dependency the family action derive names,
 - the root aggregate becomes a grouped root over the families with the flat public kind order preserved by `KINDS`.
Idempotent: a staged file is regenerated from its live base each run.
"""
import json, os, re, subprocess, sys
ROOT = "/Users/ueli/Documents/semio"
TICKET = os.path.join(ROOT, ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️29/PLAY-SEMIO-TECH-STATIC-RELEASE-DEPLOY")
STAGE = "/Users/ueli/Documents/semio-stages/energy-grouped"
MUT = "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations"
ROOT_FILE = f"{MUT}/🦀️.rs"
env = dict(os.environ, SEMIO_MACHINE_STATE_DIRECTORY=f"{ROOT}/.cache", SEMIO_LANGUAGE="en")

def to_kebab(name):
    chars = list(name); out = []
    for i, c in enumerate(chars):
        if c in "_-":
            if out and out[-1] != "-": out.append("-")
            continue
        if c.isupper():
            prev = chars[i - 1] if i else None; nxt = chars[i + 1] if i + 1 < len(chars) else None
            boundary = False
            if prev is not None and (prev.islower() or prev.isdigit()): boundary = True
            elif prev is not None and prev.isupper(): boundary = nxt is not None and nxt.islower()
            if boundary and out and out[-1] != "-": out.append("-")
            out.append(c.lower())
        else: out.append(c)
    return "".join(out)

def pascal(alias):
    return "".join(part.capitalize() for part in alias.removesuffix("_mutations").split("_"))

def snake(name):
    return to_kebab(name).replace("-", "_")

root_src = open(os.path.join(ROOT, ROOT_FILE)).read()
aliases = {m.group(2): m.group(1) for m in re.finditer(r"extern crate (semio_s_artifact_energy_model_mut_\w+) as (\w+);", root_src)}
crates = {}
for d, _, files in os.walk(os.path.join(ROOT, MUT)):
    if "Cargo.toml" in files and d.endswith("📦️packages/🦀️rust"):
        text = open(os.path.join(d, "Cargo.toml")).read()
        m = re.search(r'^name = "(semio-s-artifact-energy-model-mut-[^"]+)"', text, re.M)
        if m:
            lib = re.search(r'^\[lib\]\s*path = "([^"]+)"', text, re.M).group(1)
            crates[m.group(1).replace("-", "_")] = (os.path.relpath(os.path.join(d, "Cargo.toml"), ROOT), os.path.relpath(os.path.normpath(os.path.join(d, lib)), ROOT))
enum = re.search(r"pub enum EnergyModelMutation \{(.*?)\n\}", root_src, re.S)
variants = re.findall(r"^\s+(\w+)\(crate::(\w+)::(\w+)\),", enum.group(1), re.M)
assert len(variants) == 306, len(variants)
authority = json.load(open(os.path.join(ROOT, "🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/✨️derive/🔣️mutation-authority.json")))
domain_registry = next(rows for root, rows in authority["mutationDomainOwners"].items() if root == MUT)
canonical = [kind for operations in domain_registry.values() for kind in operations.values()]
by_kind = {to_kebab(variant): (variant, alias, leaf) for variant, alias, leaf in variants}
assert sorted(by_kind) == sorted(canonical), "the authority registry and the authored roster disagree"
families = {}
for kind in canonical:
    variant, alias, leaf = by_kind[kind]
    families.setdefault(alias, []).append((variant, leaf))
print(f"{len(variants)} leaves in {len(families)} families")

def stage(paths):
    paths = [path for path in paths if not os.path.exists(os.path.join(STAGE, "tree", path))]
    if not paths: return
    subprocess.run(["repo", "land", "checkout", STAGE, *paths], cwd=TICKET, env=env, check=True, capture_output=True)

def staged(path):
    return os.path.join(STAGE, "tree", path)

def family_source(alias, leaves, emoji):
    group = f"{pascal(alias)}Mutation"
    body = "\n".join(f"    {variant}(crate::{leaf})," for variant, leaf in leaves)
    return group, f'''
//#region 🔖️Family
/// {emoji} Dispatch for the {alias.removesuffix("_mutations").replace("_", " ")} mutation family; the grouped energy aggregate forwards to it.
#[derive(Clone, Debug, PartialEq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_framework_dsl_record_derive::DslEnum, dsl::Mutations, semio_framework_value::NativeReceive, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_s_artifact_energy_model_native_derive::EnergyNativeTargets, semio_s_artifact_energy_model_native_derive::EnergyNativeActions)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutations(snapshot = snapshot::EnergyModelSnapshot, diff = diff::EnergyModelDiff, schema = "energy.model", reference = snapshot::reference::EnergyModelSnapshot, reference_diff = diff::ReferenceEnergyModelDiff, group, retained)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum {group} {{
{body}
}}
//#endregion 🔖️Family
'''

touched = []
registry = {}
for alias, leaves in families.items():
    crate = aliases[alias]
    manifest, lib = crates[crate]
    stage([manifest, lib]); touched += [manifest, lib]
    emoji = os.path.basename(os.path.dirname(lib))[:1] if os.path.basename(os.path.dirname(lib)) else "🧩"
    emoji = re.match(r"(\S)", os.path.basename(os.path.dirname(lib))).group(1) + "️"
    group, source = family_source(alias, leaves, emoji)
    path = staged(lib); text = open(path).read()
    if "extern crate semio_os_kernel as semio_os_command;" not in text:
        anchor = "extern crate semio_os_kernel as protocol;"
        assert anchor in text, lib
        text = text.replace(anchor, anchor + "\nextern crate semio_os_kernel as semio_os_command;", 1)
    text = re.sub(r"\n//#region 🔖️Family.*?//#endregion 🔖️Family\n", "\n", text, flags=re.S).rstrip("\n") + "\n" + source
    open(path, "w").write(text)
    mpath = staged(manifest); manifest_text = open(mpath).read()
    single = "semio-s-artifact-energy-model-native-mutations-single"
    if not re.search(r"^" + re.escape(single) + r"\s*=", manifest_text, re.M):
        manifest_text = manifest_text.replace("[dependencies]\n", f"[dependencies]\n{single} = {{ workspace = true }}\n", 1)
        open(mpath, "w").write(manifest_text)
    registry[alias] = group

family_variants = []
conversions = []
for alias in families:
    group = registry[alias]; name = group.removesuffix("Mutation")
    family_variants.append(f"    {name}(crate::{alias}::{group}),")
    conversions.append(f"crate::{alias}::{snake(group)}_leaf_conversions!(EnergyModelMutation, EnergyModelMutation::{name});")
start = root_src.index("//#region 🔖️Aggregate")
end = root_src.index("//#endregion 🔖️Aggregate")
header = root_src[:start]
rest = root_src[end:]
derive_line = [l for l in root_src[start:end].splitlines() if l.startswith("#[derive(")][0]
aggregate = f'''//#region 🔖️Aggregate
/// 🚪️ Closed semantic mutation vocabulary for an energy model: one family enum per mutation crate, each family wrapping its handcrafted leaves, so no leaf dispatch is expanded in this crate. Every ordered table (descriptors, semantic kinds, input schemas, text variants) is the concatenation of the families in the order of the authority registry `mutationDomainOwners`: families by first registered operation, leaves by registry position.
{derive_line}
#[canonical_json(owner = semio_framework_pack_json)]
#[dsl(grouped)]
#[value(grouped, tag = "mutation")]
#[mutations(snapshot = EnergyModelSnapshot, diff = EnergyModelDiff, schema = "energy.model", reference = snapshot::reference::EnergyModelSnapshot, reference_diff = diff::ReferenceEnergyModelDiff, grouped, retained)]
pub enum EnergyModelMutation {{
{chr(10).join(family_variants)}
}}

{chr(10).join(conversions)}

'''
stage([ROOT_FILE]); touched.append(ROOT_FILE)
open(staged(ROOT_FILE), "w").write(header + aggregate + rest)
json.dump([to_kebab(variant) for leaves in families.values() for variant, _ in leaves], open(os.path.join(STAGE, "canonical-kinds.json"), "w"), indent=1)
print("families", len(registry), "files", len(touched))
