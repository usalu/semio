#!/usr/bin/env python3
"""🧱️ Builds the S1 stage (stdio hosted-runtime lane for every artifact) under 🗑️generated/s1.

Edit-only: reads the live files, applies asserted edits and writes the results to a stage tree that mirrors
repo-relative paths. Never touches the live tree. Re-run after every live change of an input.
"""
import json
import os
import re
import shutil
import sys

R = "/Users/ueli/Documents/semio"
T = R + "/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️29/PLAY-SEMIO-TECH-STATIC-RELEASE-DEPLOY"
S = T + "/🗑️generated/s1"
ARTIFACTS = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts"
HUB = "🌎️hub/🧩️compositions/🗄️stdio"
CONTRACT = "✏️s/🔌️plugins/🗄️stdio/📇️registry"
DEF_DIR = "📜️definition"
DEF_MANIFEST = DEF_DIR + "/📦️packages/🦀️rust/Cargo.toml"
UNHOSTED = {"md": "stdio", "idf": None}
staged = []


def live(rel):
    with open(os.path.join(R, rel), encoding="utf-8") as handle:
        return handle.read()


def put(rel, text):
    path = os.path.join(S, rel)
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w", encoding="utf-8") as handle:
        handle.write(text)
    staged.append(rel)


def sub(text, old, new, count=1, label=""):
    found = text.count(old)
    assert found == count, "%s: expected %d occurrence(s), found %d of %r" % (label, count, found, old[:90])
    return text.replace(old, new)


def rows():
    out = []
    for entry in sorted(os.listdir(os.path.join(R, ARTIFACTS))):
        rel = "%s/%s/🧩️composition/🔣️.json" % (ARTIFACTS, entry)
        if os.path.exists(os.path.join(R, rel)):
            out.append((entry, rel, json.loads(live(rel))))
    return out


def lane_rows():
    lane = []
    for entry, rel, row in rows():
        if row["artifact"] in UNHOSTED:
            continue
        owners = {app["owner"] for app in row["apps"]}
        assert len(owners) == 1, "%s apps span owners %s" % (row["artifact"], owners)
        lane.append((entry, rel, row, owners.pop()))
    return lane


def add_member(cargo, member, label):
    match = re.search(r"^members\s*=\s*\[(.*?)\]", cargo, re.S | re.M)
    assert match, label + ": no members"
    body = match.group(1)
    if "\n" in body:
        lines = body.rstrip().split("\n")
        last = lines[-1]
        indent = re.match(r"\s*", last).group(0)
        if not last.rstrip().endswith(","):
            lines[-1] = last.rstrip() + ","
        lines.append('%s"%s",' % (indent, member))
        new = "\n".join(lines) + "\n"
    else:
        new = body.rstrip() + ', "%s"' % member
    return cargo[: match.start(1)] + new + cargo[match.end(1):]


def definition_source(artifact, constraint):
    constant = (
        'Some(include_str!("../🧬️schema/🔣️.json"))' if constraint else "None"
    )
    return (
        "//! 🎪 `stdio.%s` artifact definition: the schema-owned definition and formats, linking no codec, editor or viewer.\n\n"
        "/// 📜 Schema-owned package definition.\n"
        'pub const ARTIFACT_DEFINITION_SCHEMA: &str = include_str!("../📜️artifact-definition.json");\n\n'
        "/// 🛂️ The owner constraint the definition must satisfy, when the artifact authors one.\n"
        "pub const ARTIFACT_DEFINITION_CONSTRAINT: Option<&str> = %s;\n\n"
        "/// 🧾️ The authored definition without executable bindings: the runtime host binds them.\n"
        "pub fn definition() -> Result<semio_plugin::ArtifactDefinition, semio_plugin::PluginAssemblyError> {\n"
        "    semio_s_artifact_stdio_contract::catalog_definition_from_schema(ARTIFACT_DEFINITION_SCHEMA).map(|authored| authored.definition)\n"
        "}\n\n"
        "/// 🗂️ The formats its owned schema declares.\n"
        "pub fn formats() -> Result<Vec<semio_plugin::io::FormatDescriptor>, semio_plugin::ArtifactDefinitionError> {\n"
        "    semio_s_artifact_stdio_contract::format_descriptors(ARTIFACT_DEFINITION_SCHEMA)\n"
        "}\n"
    ) % (artifact, constant)


def definition_manifest(package, lints):
    return (
        "[package]\n"
        'workspace = "../../.."\n'
        'name = "%s-definition"\n'
        "version.workspace = true\n"
        "edition.workspace = true\n"
        "rust-version.workspace = true\n"
        'description = "Stdio artifact definition: the schema-owned definition of %s"\n\n'
        "[package.metadata.semio]\n"
        'role = "artifact"\n\n'
        "%s"
        "[lib]\n"
        'path = "../../🦀️.rs"\n\n'
        "[dependencies]\n"
        'semio-plugin = { path = "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📦️packages/🦀️rust" }\n'
        'semio-s-artifact-stdio-contract = { path = "../../../../../📇️registry/🧬️contract/📦️packages/🦀️rust" }\n'
    ) % (package, package, "[lints]\nworkspace = true\n\n" if lints else "")


def artifact_crates(lane):
    hub = live("🌎️hub/Cargo.toml")
    pairs = []
    for entry, rel, row, owner in lane:
        directory = "%s/%s" % (ARTIFACTS, entry)
        package = row["package"]
        text = live(rel)
        if row["artifact"] == "ifc":
            ifc = live(directory + "/🦀️.rs")
            ifc = sub(
                ifc,
                'pub const ARTIFACT_DEFINITION_SCHEMA: &str = include_str!("📜️artifact-definition.json");\n',
                'pub const ARTIFACT_DEFINITION_SCHEMA: &str = include_str!("📜️artifact-definition.json");\n\n'
                "/// 🛂️ The owner constraint the definition must satisfy, when the artifact authors one.\n"
                "pub const ARTIFACT_DEFINITION_CONSTRAINT: Option<&str> = None;\n",
                label="ifc",
            )
            put(directory + "/🦀️.rs", ifc)
            assert row["runtimeHost"] == owner == "stdio-bim"
            continue
        if row["artifact"] == "semio":
            assert row["catalogPackage"] == "semio-s-artifact-stdio-semio-catalog" and row["runtimeHost"] == owner == "stdio-semio"
            text = sub(text, '"package": "semio-s-artifact-stdio-semio",', '"package": "semio-s-artifact-stdio-semio-definition",', label="semio")
            text = sub(text, '"symbolPackages": [\n', '"symbolPackages": [\n    "semio-s-artifact-stdio-semio",\n', label="semio")
        else:
            assert row["catalogPackage"] is None and "runtimeHost" not in row, row["artifact"]
            text = sub(text, '"package": "%s",' % package, '"package": "%s-definition",' % package, label=row["artifact"])
            text = sub(text, '"catalogPackage": null,', '"catalogPackage": "%s",\n  "runtimeHost": "%s",' % (package, owner), label=row["artifact"])
        put(rel, text)
        cargo = live(directory + "/Cargo.toml")
        lints = "[workspace.lints.rust]" in cargo
        put(directory + "/Cargo.toml", add_member(cargo, DEF_DIR + "/📦️packages/🦀️rust", row["artifact"]))
        constraint = row["artifact"] in ("gltf", "epw")
        if constraint:
            assert os.path.exists(os.path.join(R, directory, "🧬️schema/🔣️.json")), row["artifact"]
        put(directory + "/" + DEF_DIR + "/🦀️.rs", definition_source(row["artifact"], constraint))
        put(directory + "/" + DEF_MANIFEST, definition_manifest(package, lints))
        name = package + "-definition"
        line = '%s = { path = "../%s/%s/%s/📦️packages/🦀️rust" }\n' % (name, ARTIFACTS, entry, DEF_DIR)
        pairs.append((package, line, name))
    for package, line, name in pairs:
        anchor = [l for l in hub.split("\n") if l.startswith(package + " = { path = ")]
        assert len(anchor) == 1, package
        hub = hub.replace(anchor[0] + "\n", anchor[0] + "\n" + line, 1)
    put("🌎️hub/Cargo.toml", hub)


def lane_fixture(lane):
    hosts = {}
    for entry, rel, row, owner in lane:
        hosts.setdefault(owner, []).append(row["artifact"])
    return {
        "schema": "semio.stdio.hosted-lane/v1",
        "unhosted": {"md": "stdio"},
        "definitionOnly": ["idf"],
        "hosts": {host: sorted(items) for host, items in sorted(hosts.items())},
    }


LANE_SCHEMA = {
    "$schema": "http://json-schema.org/draft-07/schema#",
    "$id": "https://json.schemas.assets.semio-tech.com/hub/compositions/stdio/composition/tests/hosted-lane.json",
    "type": "object",
    "additionalProperties": False,
    "required": ["schema", "unhosted", "definitionOnly", "hosts"],
    "properties": {
        "schema": {"const": "semio.stdio.hosted-lane/v1"},
        "unhosted": {"type": "object", "additionalProperties": {"type": "string", "pattern": "^[a-z][a-z0-9-]*$"}, "minProperties": 1},
        "definitionOnly": {"type": "array", "uniqueItems": True, "items": {"type": "string", "pattern": "^[a-z][a-z0-9]*$"}},
        "hosts": {
            "type": "object",
            "minProperties": 1,
            "additionalProperties": {"type": "array", "minItems": 1, "uniqueItems": True, "items": {"type": "string", "pattern": "^[a-z][a-z0-9]*$"}},
        },
    },
}


LANE_TEST = r'''import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import * as toml from "@iarna/toml";
import {existsSync,readdirSync,readFileSync} from "node:fs";
import {resolve} from "node:path";
import fixture from "./🔣️.json";
import schema from "./🧬️.json";
import {admitCompositionContributionV1} from "../../📋️contract/🟦️.ts";
const root=resolve(import.meta.dir,"../../../../../..");
const hub=resolve(root,"🌎️hub/🧩️compositions/🗄️stdio");
const artifacts=resolve(root,"✏️s/🔌️plugins/🗄️stdio/🗿️artifacts");
const rows=()=>readdirSync(artifacts,{withFileTypes:true}).filter(entry=>entry.isDirectory()&&existsSync(resolve(artifacts,entry.name,"🧩️composition/🔣️.json"))).map(entry=>({directory:resolve(artifacts,entry.name),row:admitCompositionContributionV1(JSON.parse(readFileSync(resolve(artifacts,entry.name,"🧩️composition/🔣️.json"),"utf8")))}));
const pairs=Object.entries(fixture.hosts).flatMap(([host,list])=>list.map(artifact=>[artifact,host] as [string,string])).sort();
test("the hosted lane fixture satisfies its neutral schema and names every artifact exactly once",()=>{
 const validate=new Ajv({strict:true}).compile(schema);
 expect(validate(fixture),JSON.stringify(validate.errors)).toBe(true);
 const names=[...pairs.map(pair=>pair[0]),...Object.keys(fixture.unhosted),...fixture.definitionOnly];
 expect(new Set(names).size).toBe(names.length);
 expect(names.sort()).toEqual(rows().map(entry=>entry.row.artifact).sort());
});
test("independent SQLite join of authored apps and runtime hosts reproduces the lane map",()=>{
 const db=new Database(":memory:");
 try{
  db.run("CREATE TABLE app (artifact TEXT, owner TEXT)");
  db.run("CREATE TABLE host (artifact TEXT PRIMARY KEY, host TEXT)");
  for(const {row} of rows()){
   for(const app of row.apps)db.run("INSERT INTO app VALUES (?,?)",[row.artifact,app.owner]);
   if(row.runtimeHost!==undefined)db.run("INSERT INTO host VALUES (?,?)",[row.artifact,row.runtimeHost]);
  }
  const owned=db.query("SELECT artifact, MIN(owner) AS owner, COUNT(DISTINCT owner) AS owners FROM app GROUP BY artifact").all() as {artifact:string;owner:string;owners:number}[];
  expect(owned.every(entry=>entry.owners===1)).toBe(true);
  const hosted=db.query("SELECT artifact, host FROM host ORDER BY artifact").all() as {artifact:string;host:string}[];
  expect(hosted.map(entry=>[entry.artifact,entry.host]).sort()).toEqual(pairs);
  const ownedByHost=owned.filter(entry=>entry.owner!=="stdio").map(entry=>[entry.artifact,entry.owner]).sort();
  expect(ownedByHost).toEqual(pairs);
  expect(db.query("SELECT artifact FROM app WHERE owner = 'stdio' ORDER BY artifact").all().map((entry:any)=>entry.artifact).filter((value,index,all)=>all.indexOf(value)===index)).toEqual(Object.keys(fixture.unhosted));
  for(const artifact of fixture.definitionOnly)expect(db.query("SELECT 1 FROM app WHERE artifact = ?").all(artifact)).toEqual([]);
 }finally{db.close();}
});
test("only the unhosted owner keeps a runtime and the hosts are declared deployable owners",()=>{
 const owners=JSON.parse(readFileSync(resolve(hub,"🧩️composition/🔣️.json"),"utf8")).owners as {id:string;main:boolean}[];
 expect(owners.filter(owner=>owner.main).map(owner=>owner.id)).toEqual(Object.values(fixture.unhosted).filter((value,index,all)=>all.indexOf(value)===index));
 for(const host of Object.keys(fixture.hosts))expect(owners.find(owner=>owner.id===host)?.main).toBe(false);
 for(const {row} of rows())if(row.runtimeHost===undefined)expect(row.catalogPackage===null||row.artifact==="idf").toBe(true);
});
test("every hosted artifact has a definition-only crate that links nothing but the contract and the plugin API",()=>{
 const hubManifest=readFileSync(resolve(root,"🌎️hub/Cargo.toml"),"utf8");
 const hubToml=toml.parse(hubManifest) as any;
 for(const {directory,row} of rows().filter(entry=>entry.row.runtimeHost!==undefined)){
  const crate=row.artifact==="ifc"?resolve(directory,"📦️packages/🦀️rust"):resolve(directory,"📜️definition/📦️packages/🦀️rust");
  const source=readFileSync(resolve(crate,"Cargo.toml"),"utf8");
  const parsed=Bun.TOML.parse(source) as any;
  expect(parsed).toEqual(toml.parse(source));
  const name=row.package;
  expect(parsed.package.name).toBe(name);
  expect(Object.keys(parsed.dependencies).sort()).toEqual(["semio-plugin","semio-s-artifact-stdio-contract"]);
  const lib=readFileSync(resolve(crate,parsed.lib.path),"utf8");
  expect(lib).toContain("pub fn definition()");
  expect(lib).toContain("pub fn formats()");
  expect(lib).toContain("pub const ARTIFACT_DEFINITION_CONSTRAINT: Option<&str>");
  expect(lib).toContain(row.artifact==="ifc"?'include_str!("📜️artifact-definition.json")':'include_str!("../📜️artifact-definition.json")');
  expect(hubToml.workspace.dependencies[name]?.path).toBeDefined();
  expect(resolve(root,"🌎️hub",hubToml.workspace.dependencies[name].path)).toBe(crate);
  if(row.artifact!=="ifc"){
   const workspace=toml.parse(readFileSync(resolve(directory,"Cargo.toml"),"utf8")) as any;
   expect(workspace.workspace.members).toContain("📜️definition/📦️packages/🦀️rust");
  }
 }
});
test("a runtime-hosted contribution may carry native factories but never apps of another owner",()=>{
 const png=rows().find(entry=>entry.row.artifact==="png")!.row;
 expect(png.nativeFactories.length).toBeGreaterThan(0);
 expect(png.runtimeHost).toBe("stdio-image");
 expect(png.package).toBe(png.catalogPackage+"-definition");
 const raw=JSON.parse(JSON.stringify(png));
 expect(admitCompositionContributionV1(raw).runtimeHost).toBe("stdio-image");
 expect(()=>admitCompositionContributionV1({...raw,apps:raw.apps.map((app:any,index:number)=>index===0?{...app,owner:"stdio-media"}:app)})).toThrow();
 expect(()=>admitCompositionContributionV1({...raw,catalogPackage:null})).toThrow();
});
'''


def generator_edits():
    gen_rel = HUB + "/🧩️composition/🟦️.ts"
    text = live(gen_rel)
    text = sub(
        text,
        "/** 🔤️ The Rust path prefixes a contribution's symbols may start with: its package and its declared symbol packages. */\nfunction symbolPrefixes(contribution: CompositionContributionV1): string[] {\n  return [contribution.package, ...contribution.symbolPackages].map((name) => name.replaceAll(\"-\", \"_\") + \"::\");\n}",
        "/** 📦️ Every Cargo package a contribution names: its definition package, its catalog package and its symbol packages. */\nfunction contributionPackages(contribution: CompositionContributionV1): string[] {\n  return [contribution.package, ...(contribution.catalogPackage === null ? [] : [contribution.catalogPackage]), ...contribution.symbolPackages];\n}\n\n/** 🔤️ The Rust path prefixes a contribution's symbols may start with: those of every package it names. */\nfunction symbolPrefixes(contribution: CompositionContributionV1): string[] {\n  return contributionPackages(contribution).map((name) => name.replaceAll(\"-\", \"_\") + \"::\");\n}",
        label="symbolPrefixes",
    )
    text = sub(
        text,
        "if (contribution.package !== packageManifest.package.name) throw new Error(`Contribution package does not match its physical Cargo owner: ${entry.name}`);",
        "if (!contributionPackages(contribution).includes(packageManifest.package.name)) throw new Error(`Contribution packages do not name their physical Cargo owner: ${entry.name}`);",
        label="cargo owner",
    )
    text = sub(
        text,
        "/** 🔌️ The owner's `plugin()` over the app enum `apps`",
        "/** 🏷️ The kind specs a runtime host publishes for the native codecs of an artifact it hosts: exactly what the catalog owner published before the runtime moved to its host. */\nfunction nativeKindsSource(row: CompositionContributionV1, owner: OwnerV1): string {\n  if (row.runtimeHost !== owner.id || !row.nativeFactories.length) return \"\";\n  return `\\n    for factory in ${row.catalogPackage!.replaceAll(\"-\", \"_\")}::native_codecs() { builder = builder.artifact_kind((factory.kind)()); }`;\n}\n\n/** 🔌️ The owner's `plugin()` over the app enum `apps`",
        label="kinds fn",
    )
    text = sub(
        text,
        ".map_err(PluginAssemblyError::definition)?)`};`).join(\"\\n\") + hostedCatalogSource(owner, hosted);",
        ".map_err(PluginAssemblyError::definition)?)`};${nativeKindsSource(row, owner)}`).join(\"\\n\") + hostedCatalogSource(owner, hosted);",
        label="kinds use",
    )
    text = sub(
        text,
        "ArtifactContribution { definition_constraint: None, identity: ${JSON.stringify(row.artifact)}, schema: ${crate}::ARTIFACT_DEFINITION_SCHEMA,",
        "ArtifactContribution { definition_constraint: ${crate}::ARTIFACT_DEFINITION_CONSTRAINT, identity: ${JSON.stringify(row.artifact)}, schema: ${crate}::ARTIFACT_DEFINITION_SCHEMA,",
        label="constraint",
    )
    text = sub(
        text,
        "throw new Error(\"Artifact runtime host is not a declared deployable composition owner\");\n",
        "throw new Error(\"Artifact runtime host is not a declared deployable composition owner\");\n  if (rows.some((row) => row.apps.some((app) => !config.find((owner) => owner.id === app.owner)!.main && row.runtimeHost !== app.owner))) throw new Error(\"Artifact apps of a deployable composition owner need that owner as their runtime host\");\n",
        label="owner rule",
    )
    put(gen_rel, text)

    contract_rel = HUB + "/🧩️composition/📋️contract/🟦️.ts"
    text = live(contract_rel)
    text = sub(
        text,
        "if (runtimeHost !== undefined && (catalogPackage === null || nativeFactories.length > 0 || apps.some((app) => app.owner !== runtimeHost))) throw new Error(\"A runtime-hosted contribution needs a catalog package, no native factory and every app owned by its runtime host\");",
        "if (runtimeHost !== undefined && (catalogPackage === null || apps.some((app) => app.owner !== runtimeHost))) throw new Error(\"A runtime-hosted contribution needs a catalog package and every app owned by its runtime host\");",
        label="contract rule",
    )
    put(contract_rel, text)

    schema_rel = HUB + "/🧩️composition/📋️contract/🧬️schema/🔣️.json"
    text = live(schema_rel)
    text = sub(
        text,
        "and the host publishes the runtime catalog topic.",
        "and the host publishes the runtime catalog topic, the kind specs of its native codecs and their receipts.",
        label="schema doc",
    )
    text = sub(
        text,
        "🧩️ The crate whose `contribution()` the full catalog selects instead of `package`'s, or null when `package` is its own catalog.",
        "🧩️ The crate whose `contribution()` the native runtime roster selects instead of `package`'s (the definition crate of a runtime-hosted artifact), or null when `package` is its own catalog.",
        label="schema catalog doc",
    )
    put(schema_rel, text)


def test_edits(lane):
    fixture = lane_fixture(lane)
    base = HUB + "/🧩️composition/🧪️tests/🏠️hosted-lane"
    put(base + "/🔣️.json", json.dumps(fixture, indent=2, ensure_ascii=False) + "\n")
    put(base + "/🧬️.json", json.dumps(LANE_SCHEMA, indent=2, ensure_ascii=False) + "\n")
    put(base + "/🟦️.ts", LANE_TEST)
    rel = HUB + "/🧩️composition/🧪️tests/🏠️runtime-host/🟦️.ts"
    text = live(rel)
    text = sub(
        text,
        'import * as toml from "@iarna/toml";\n',
        'import * as toml from "@iarna/toml";\nimport lane from "../🏠️hosted-lane/🔣️.json";\n',
        label="runtime-host import",
    )
    text = sub(
        text,
        'expect(hosted.map(row=>[row.artifact,row.runtimeHost]).sort()).toEqual([["ifc","stdio-bim"],["semio","stdio-semio"]]);',
        'expect(hosted.map(row=>[row.artifact,row.runtimeHost]).sort()).toEqual(Object.entries(lane.hosts).flatMap(([host,list])=>list.map(artifact=>[artifact,host])).sort());',
        label="runtime-host map",
    )
    put(rel, text)


def rust_edits(lane):
    fixture_hosts = sorted(lane_fixture(lane)["hosts"])
    reg_rel = CONTRACT + "/🦀️.rs"
    text = live(reg_rel)
    text = sub(
        text,
        "    pub fn native_codec_factories(&self) -> Vec<NativeCodecFactory> {\n        self.contributions.iter().flat_map(|contribution| (contribution.native_codecs)()).collect()\n    }\n",
        "    pub fn native_codec_factories(&self) -> Vec<NativeCodecFactory> {\n        self.contributions.iter().filter(|contribution| !self.runtime_hosts.contains_key(contribution.identity)).flat_map(|contribution| (contribution.native_codecs)()).collect()\n    }\n\n"
        "    /// 🏠 Lists the native codec factories of the artifacts one composition owner hosts, in contribution order.\n"
        "    pub fn hosted_native_codec_factories(&self, host: &str) -> Vec<NativeCodecFactory> {\n        self.hosted_by(host).iter().flat_map(|contribution| (contribution.native_codecs)()).collect()\n    }\n",
        label="factories",
    )
    text = sub(text, "    /// 🏭 Lists artifact-owned native codec factories in contribution order.\n", "    /// 🏭 Lists the native codec factories of the artifacts this roster's owner runs itself, in contribution order; hosted artifacts belong to their host.\n", label="factories doc")
    old_receipts = (
        "    /// 🧷 Verifies schema-authorized factory receipts and catalog-wide ownership uniqueness.\n"
        "    pub fn native_codec_factory_receipts(&self, plugin_id: &'static str, package_id: &str, package_version: &'static str) -> Result<Vec<NativeCodecFactoryReceipt>, PluginAssemblyError> {\n"
        "        let mut receipts = Vec::new();\n"
        "        let mut factory_ids = BTreeSet::new();\n"
        "        let mut descriptor_ids = BTreeSet::new();\n"
        "        let mut receipt_keys = BTreeSet::new();\n"
        "        for contribution in &self.contributions {\n"
    )
    new_receipts = (
        "    /// 🧷 Verifies schema-authorized factory receipts of the artifacts the owner runs itself and their catalog-wide ownership uniqueness.\n"
        "    pub fn native_codec_factory_receipts(&self, plugin_id: &'static str, package_id: &str, package_version: &'static str) -> Result<Vec<NativeCodecFactoryReceipt>, PluginAssemblyError> {\n"
        "        Self::receipts_of(self.contributions.iter().filter(|contribution| !self.runtime_hosts.contains_key(contribution.identity)), plugin_id, package_id, package_version)\n"
        "    }\n\n"
        "    /// 🏠 Verifies the receipts of the artifacts one composition owner hosts, issued under the host's own identity.\n"
        "    pub fn hosted_native_codec_factory_receipts(&self, host: &'static str, package_id: &str, package_version: &'static str) -> Result<Vec<NativeCodecFactoryReceipt>, PluginAssemblyError> {\n"
        "        let hosted = self.hosted_by(host);\n"
        "        Self::receipts_of(hosted.iter(), host, package_id, package_version)\n"
        "    }\n\n"
        "    fn receipts_of<'a>(contributions: impl Iterator<Item = &'a ArtifactContribution>, plugin_id: &'static str, package_id: &str, package_version: &'static str) -> Result<Vec<NativeCodecFactoryReceipt>, PluginAssemblyError> {\n"
        "        let mut receipts = Vec::new();\n"
        "        let mut factory_ids = BTreeSet::new();\n"
        "        let mut descriptor_ids = BTreeSet::new();\n"
        "        let mut receipt_keys = BTreeSet::new();\n"
        "        for contribution in contributions {\n"
    )
    text = sub(text, old_receipts, new_receipts, label="receipts")
    put(reg_rel, text)

    facade_rel = CONTRACT + "/🧬️contract/🦀️.rs"
    text = live(facade_rel)
    text = sub(text, "    artifact_definition_lookup_count, artifact_definition_parse_count, capability_ledger, definition_from_schema,", "    artifact_definition_lookup_count, artifact_definition_parse_count, capability_ledger, catalog_definition_from_schema, definition_from_schema,", label="facade")
    text = sub(text, "ArtifactSchemaSummary,\n    CapabilityCounts,", "ArtifactSchemaSummary,\n    CatalogArtifactDefinition, CatalogNativeCodec, CapabilityCounts,", label="facade types")
    put(facade_rel, text)

    proj_rel = HUB + "/🔌️plugin/📇️catalog/🏗️projection/🦀️.rs"
    text = live(proj_rel)
    text = sub(
        text,
        "fn validate_native_openable_projection(receipts: &[NativeCodecFactoryReceipt], factories: &[NativeCodecFactory]) -> Result<(), PluginAssemblyError> {\n"
        "    let provider = semio_framework_pack_json::from_json_str(include_str!(\"../📜️native-codec-factories.json\"), semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| failure(format!(\"cannot parse native codec receipt projection: {error}\")))?;\n"
        "    validate_native_openable_projection_provider(&provider)?;\n"
        "    let projected_ids = provider.receipts.iter().map(|receipt| receipt.factory_id.as_str()).collect::<BTreeSet<_>>();\n"
        "    if projected_ids.len() != provider.receipts.len() {\n"
        "        return Err(failure(\"native codec receipt projection repeats a factory identity\"));\n"
        "    }\n",
        "/// 📜️ The complete authored native codec receipt projection, parsed and identity-checked.\n"
        "fn native_openable_projection() -> Result<NativeOpenableProviderSourceV1, PluginAssemblyError> {\n"
        "    let provider = semio_framework_pack_json::from_json_str(include_str!(\"../📜️native-codec-factories.json\"), semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| failure(format!(\"cannot parse native codec receipt projection: {error}\")))?;\n"
        "    validate_native_openable_projection_provider(&provider)?;\n"
        "    Ok(provider)\n"
        "}\n\n"
        "fn validate_native_openable_projection(receipts: &[NativeCodecFactoryReceipt], factories: &[NativeCodecFactory], artifacts: &BTreeSet<&str>) -> Result<(), PluginAssemblyError> {\n"
        "    let provider = native_openable_projection()?;\n"
        "    if provider.receipts.iter().map(|receipt| receipt.factory_id.as_str()).collect::<BTreeSet<_>>().len() != provider.receipts.len() {\n"
        "        return Err(failure(\"native codec receipt projection repeats a factory identity\"));\n"
        "    }\n"
        "    let projected_ids = provider.receipts.iter().filter(|receipt| artifacts.contains(receipt.artifact.as_str())).map(|receipt| receipt.factory_id.as_str()).collect::<BTreeSet<_>>();\n",
        label="projection validate",
    )
    text = sub(
        text,
        "    let codecs = receipts.into_iter().map(|receipt| {\n",
        "    let mut codecs: Vec<NativeCatalogCodecV1> = receipts.into_iter().map(|receipt| {\n",
        label="codecs mut",
    )
    text = sub(
        text,
        "    }).collect::<Result<_, PluginAssemblyError>>()?;\n    catalog_contribution(NATIVE_ARTIFACT_CATALOG_TOPIC, native_artifact_catalog(&CatalogIdentity { plugin_id: \"stdio\", package_id: component_package_id()? }, &definitions, codecs)?)\n}\n",
        "    }).collect::<Result<_, PluginAssemblyError>>()?;\n    codecs.extend(hosted_catalog_codecs(registry)?);\n    catalog_contribution(NATIVE_ARTIFACT_CATALOG_TOPIC, native_artifact_catalog(&CatalogIdentity { plugin_id: \"stdio\", package_id: component_package_id()? }, &definitions, codecs)?)\n}\n\n"
        "/// 🏠️ The native codec authorities of the artifacts a host runs, derived from their authored schemas and cross-checked with the receipt projection, so the owner's commitment names every codec although it links none.\n"
        "fn hosted_catalog_codecs(registry: &ContributionRegistry) -> Result<Vec<NativeCatalogCodecV1>, PluginAssemblyError> {\n"
        "    let provider = native_openable_projection()?;\n"
        "    let mut codecs = Vec::new();\n"
        "    for contribution in registry.contributions().iter().filter(|contribution| registry.runtime_host_of(contribution.identity).is_some()) {\n"
        "        let identity = format!(\"s.stdio.{}\", contribution.identity);\n"
        "        for codec in catalog_definition_from_schema(contribution.schema)?.native_codecs {\n"
        "            let projected = provider.receipts.iter().find(|receipt| receipt.factory_id == codec.factory_id).ok_or_else(|| failure(format!(\"native codec receipt projection omits {}\", codec.factory_id)))?;\n"
        "            if projected.artifact != contribution.identity\n"
        "                || projected.descriptor_codec_id != codec.descriptor_codec_id\n"
        "                || projected.runtime_capability_id != codec.runtime_capability_id\n"
        "                || projected.artifact_kind != codec.artifact_kind\n"
        "                || projected.artifact_schema != codec.schema\n"
        "                || projected.extension != codec.extension\n"
        "                || native_codec_hash(&projected.pack_schema_hash)? != codec.pack_schema_hash\n"
        "            {\n"
        "                return Err(failure(format!(\"native codec receipt projection differs from authored definition for {}\", codec.factory_id)));\n"
        "            }\n"
        "            codecs.push(NativeCatalogCodecV1 {\n"
        "                factory_id: codec.factory_id,\n"
        "                definition_identity: identity.clone(),\n"
        "                descriptor_codec_id: codec.descriptor_codec_id,\n"
        "                runtime_capability_id: codec.runtime_capability_id,\n"
        "                artifact_kind: codec.artifact_kind,\n"
        "                schema: codec.schema,\n"
        "                extension: codec.extension,\n"
        "                pack_schema_hash: catalog_hex(&codec.pack_schema_hash),\n"
        "            });\n"
        "        }\n"
        "    }\n"
        "    Ok(codecs)\n"
        "}\n",
        label="owner codecs",
    )
    text = sub(
        text,
        "    let factories = registry.native_codec_factories();\n    let mut factory_ids = BTreeSet::new();\n",
        "    let factories = registry.native_codec_factories();\n    let owned = registry.contributions().iter().filter(|contribution| registry.runtime_host_of(contribution.identity).is_none()).map(|contribution| contribution.identity).collect::<BTreeSet<_>>();\n    let mut factory_ids = BTreeSet::new();\n",
        label="owned",
    )
    text = sub(
        text,
        "    validate_native_openable_projection(&receipts, &factories)?;\n    Ok(receipts)\n}\n",
        "    validate_native_openable_projection(&receipts, &factories, &owned)?;\n    Ok(receipts)\n}\n\n"
        "/// 🏠️ The receipts of the artifacts one runtime host runs, issued under the host's own identity and verified against the same authored projection.\n"
        "pub fn hosted_native_codec_factory_receipts_for(registry: &ContributionRegistry, host: &'static str) -> Result<Vec<NativeCodecFactoryReceipt>, PluginAssemblyError> {\n"
        "    let receipts = registry.hosted_native_codec_factory_receipts(host, &format!(\"semio:{host}\"), env!(\"CARGO_PKG_VERSION\"))?;\n"
        "    let factories = registry.hosted_native_codec_factories(host);\n"
        "    let mut factory_ids = BTreeSet::new();\n"
        "    let mut descriptor_ids = BTreeSet::new();\n"
        "    let mut receipt_keys = BTreeSet::new();\n"
        "    for receipt in &receipts {\n"
        "        if !factories.iter().any(|factory| factory.id == receipt.factory_id)\n"
        "            || !factory_ids.insert(receipt.factory_id.as_str())\n"
        "            || !descriptor_ids.insert(receipt.descriptor_codec_id.as_str())\n"
        "            || !receipt_keys.insert((receipt.artifact_kind.as_str(), receipt.schema.as_str()))\n"
        "        {\n"
        "            return Err(failure(format!(\"receipt {} is not bijective with one artifact {host} hosts\", receipt.factory_id)));\n"
        "        }\n"
        "    }\n"
        "    if [receipts.len(), factories.len(), factory_ids.len(), descriptor_ids.len(), receipt_keys.len()].iter().any(|count| *count != factories.len()) {\n"
        "        return Err(failure(format!(\"native codec receipts and the artifact factories {host} hosts are not a complete bijection\")));\n"
        "    }\n"
        "    let artifacts = registry.hosted_by(host).iter().map(|contribution| contribution.identity).collect::<BTreeSet<_>>();\n"
        "    validate_native_openable_projection(&receipts, &factories, &artifacts)?;\n"
        "    Ok(receipts)\n"
        "}\n",
        label="hosted receipts",
    )
    put(proj_rel, text)

    cat_rel = HUB + "/🔌️plugin/📇️catalog/🦀️.rs"
    text = live(cat_rel)
    text = sub(
        text,
        "/// 🧬 Lists only selected native runtime roots; definition-only artifacts are absent.\npub fn native_codec_artifact_kinds() -> Vec<semio_plugin::ArtifactKindSpec> {\n    let mut kinds = Vec::new();\n    for factory in native_codec_factories() {\n        let kind = (factory.kind)();\n        if !kinds.contains(&kind) { kinds.push(kind); }\n    }\n    kinds\n}\n",
        "fn kinds_of(factories: Vec<NativeCodecFactory>) -> Vec<semio_plugin::ArtifactKindSpec> {\n    let mut kinds = Vec::new();\n    for factory in factories {\n        let kind = (factory.kind)();\n        if !kinds.contains(&kind) { kinds.push(kind); }\n    }\n    kinds\n}\n\n"
        "/// 🧬 Lists the native kinds the catalog owner itself publishes; definition-only and runtime-hosted artifacts are absent.\n"
        "pub fn owner_native_codec_artifact_kinds() -> Vec<semio_plugin::ArtifactKindSpec> {\n    kinds_of(native_codec_factories())\n}\n\n"
        "/// 🏘️ The registry that carries the runtime hosts over the complete native runtime roster.\n"
        "#[cfg(not(target_arch = \"wasm32\"))]\nfn native_receipt_registry() -> Result<ContributionRegistry, PluginAssemblyError> {\n    ContributionRegistry::new(selected_runtime_contributions())?.with_runtime_hosts(selected_runtime_hosts())\n}\n\n"
        "/// 🏷️ Lists the native kinds one runtime host publishes for the artifacts it hosts.\n"
        "#[cfg(not(target_arch = \"wasm32\"))]\npub fn hosted_native_codec_artifact_kinds(host: &str) -> Result<Vec<semio_plugin::ArtifactKindSpec>, PluginAssemblyError> {\n    Ok(kinds_of(native_receipt_registry()?.hosted_native_codec_factories(host)))\n}\n\n"
        "/// 🧬 Lists every native kind of the complete runtime roster: the owner's and those of every runtime host.\n"
        "pub fn native_codec_artifact_kinds() -> Vec<semio_plugin::ArtifactKindSpec> {\n    let mut kinds = owner_native_codec_artifact_kinds();\n    #[cfg(not(target_arch = \"wasm32\"))]\n    for host in runtime_host_plugin_ids().expect(\"selected runtime host roster\") {\n        for kind in hosted_native_codec_artifact_kinds(host).expect(\"hosted native codec kinds\") {\n            if !kinds.contains(&kind) { kinds.push(kind); }\n        }\n    }\n    kinds\n}\n",
        label="kinds",
    )
    text = sub(
        text,
        "/// 🔎️ Requires every decoded kind to equal the complete artifact-owned native catalog.\npub fn validate_native_codec_artifact_kinds(kinds: &[semio_plugin::ArtifactKindSpec]) -> Result<(), PluginAssemblyError> {\n    let expected = native_codec_artifact_kinds();\n",
        "/// 🔎️ Requires every decoded kind to equal the complete artifact-owned native catalog.\npub fn validate_native_codec_artifact_kinds(kinds: &[semio_plugin::ArtifactKindSpec]) -> Result<(), PluginAssemblyError> {\n    validate_kinds(kinds, native_codec_artifact_kinds())\n}\n\n"
        "/// 🔎️ Requires the kinds of the catalog owner's descriptor to equal the native kinds the owner itself publishes.\npub fn validate_owner_native_codec_artifact_kinds(kinds: &[semio_plugin::ArtifactKindSpec]) -> Result<(), PluginAssemblyError> {\n    validate_kinds(kinds, owner_native_codec_artifact_kinds())\n}\n\n"
        "/// 🔎️ Requires the kinds of one runtime host's descriptor to equal the native kinds of the artifacts it hosts.\n#[cfg(not(target_arch = \"wasm32\"))]\npub fn validate_hosted_native_codec_artifact_kinds(host: &str, kinds: &[semio_plugin::ArtifactKindSpec]) -> Result<(), PluginAssemblyError> {\n    validate_kinds(kinds, hosted_native_codec_artifact_kinds(host)?)\n}\n\n"
        "fn validate_kinds(kinds: &[semio_plugin::ArtifactKindSpec], expected: Vec<semio_plugin::ArtifactKindSpec>) -> Result<(), PluginAssemblyError> {\n",
        label="validate kinds",
    )
    text = sub(
        text,
        "/// 🧷 Emits receipts only when schema data explicitly authorizes the exact native factory.\npub fn native_codec_factory_receipts() -> Result<Vec<NativeCodecFactoryReceipt>, PluginAssemblyError> {\n    semio_hub_stdio_catalog_projection::native_codec_factory_receipts_for(&selected_registry()?, &artifact_assemblies()?)\n}\n",
        "/// 🧷 Emits the receipts of the complete native roster, each under its owner's identity and only when schema data explicitly authorizes the exact native factory: the catalog owner's, and on native targets every runtime host's.\npub fn native_codec_factory_receipts() -> Result<Vec<NativeCodecFactoryReceipt>, PluginAssemblyError> {\n    let mut receipts = semio_hub_stdio_catalog_projection::native_codec_factory_receipts_for(&selected_registry()?, &artifact_assemblies()?)?;\n    #[cfg(not(target_arch = \"wasm32\"))]\n    {\n        let registry = native_receipt_registry()?;\n        for host in registry.runtime_host_ids() {\n            receipts.extend(semio_hub_stdio_catalog_projection::hosted_native_codec_factory_receipts_for(&registry, host)?);\n        }\n    }\n    Ok(receipts)\n}\n",
        label="receipts",
    )
    text = sub(
        text,
        "pub fn live_native_codec_factory_receipts() -> Result<Vec<NativeCodecFactoryReceipt>, PluginAssemblyError> {\n    selected_registry()?.native_codec_factory_receipts(\"stdio\", component_package_id()?, env!(\"CARGO_PKG_VERSION\"))\n}\n",
        "pub fn live_native_codec_factory_receipts() -> Result<Vec<NativeCodecFactoryReceipt>, PluginAssemblyError> {\n    let mut receipts = selected_registry()?.native_codec_factory_receipts(\"stdio\", component_package_id()?, env!(\"CARGO_PKG_VERSION\"))?;\n    #[cfg(not(target_arch = \"wasm32\"))]\n    {\n        let registry = native_receipt_registry()?;\n        for host in registry.runtime_host_ids() {\n            receipts.extend(registry.hosted_native_codec_factory_receipts(host, &hosted_package_id(host), env!(\"CARGO_PKG_VERSION\"))?);\n        }\n    }\n    Ok(receipts)\n}\n",
        label="live receipts",
    )
    put(cat_rel, text)

    unit_rel = HUB + "/🔌️plugin/📇️catalog/🧪️tests/🔬️unit/🦀️.rs"
    text = live(unit_rel)
    text = sub(
        text,
        "    let hosts = selected_registry().unwrap().runtime_host_ids();\n    assert_eq!(hosts, vec![\"stdio-bim\", \"stdio-semio\"]);\n",
        "    let lane: serde_json::Value = serde_json::from_str(include_str!(\"../../../../🧩️composition/🧪️tests/🏠️hosted-lane/🔣️.json\")).unwrap();\n"
        "    let expected: Vec<(&str, &str)> = lane[\"hosts\"].as_object().unwrap().iter().flat_map(|(host, artifacts)| artifacts.as_array().unwrap().iter().map(move |artifact| (artifact.as_str().unwrap(), host.as_str()))).collect();\n"
        "    let hosts = selected_registry().unwrap().runtime_host_ids();\n"
        "    assert_eq!(hosts, lane[\"hosts\"].as_object().unwrap().keys().map(String::as_str).collect::<Vec<_>>());\n"
        "    let mut actual = selected_runtime_hosts().to_vec();\n    let mut expected_sorted = expected.clone();\n    actual.sort();\n    expected_sorted.sort();\n    assert_eq!(actual, expected_sorted);\n"
        "    let unhosted: Vec<&str> = lane[\"unhosted\"].as_object().unwrap().keys().map(String::as_str).collect();\n"
        "    assert!(selected_registry().unwrap().contributions().iter().all(|contribution| unhosted.contains(&contribution.identity) || lane[\"definitionOnly\"].as_array().unwrap().iter().any(|item| item == contribution.identity) || selected_registry().unwrap().runtime_host_of(contribution.identity).is_some()));\n",
        label="unit law",
    )
    text += (
        "\n/// 🏠️ LAW: the owner and its hosts partition the complete native receipts: every receipt is issued under exactly one owner identity, and the hosts' receipts are exactly those of the artifacts they host.\n"
        "#[cfg(not(target_arch = \"wasm32\"))]\n#[test]\nfn native_receipts_partition_by_owner_identity() {\n"
        "    let all = live_native_codec_factory_receipts().unwrap();\n"
        "    let hosts = runtime_host_plugin_ids().unwrap();\n"
        "    for receipt in &all {\n        assert!(receipt.plugin_id == \"stdio\" || hosts.contains(&receipt.plugin_id), \"{} has a foreign owner {}\", receipt.factory_id, receipt.plugin_id);\n        assert_eq!(receipt.package_id, format!(\"semio:{}\", receipt.plugin_id));\n    }\n"
        "    assert_eq!(all.iter().filter(|receipt| receipt.plugin_id == \"stdio\").count(), native_codec_factories().len());\n"
        "    let registry = selected_registry().unwrap();\n"
        "    for host in hosts {\n        let hosted: BTreeSet<_> = registry.hosted_by(host).iter().map(|contribution| contribution.identity).collect();\n        let issued = all.iter().filter(|receipt| receipt.plugin_id == host).map(|receipt| receipt.artifact_kind.trim_start_matches(\"s.stdio.\").to_owned()).collect::<BTreeSet<_>>();\n        assert!(issued.iter().all(|kind| hosted.iter().any(|artifact| kind == artifact || kind.starts_with(artifact))), \"{host} issued receipts outside its hosted artifacts\");\n    }\n"
        "    let kinds = native_codec_artifact_kinds();\n    assert_eq!(kinds.iter().map(|kind| kind.id.as_str()).collect::<BTreeSet<_>>(), all.iter().map(|receipt| receipt.artifact_kind.as_str()).collect());\n}\n"
    )
    put(unit_rel, text)

    prov_rel = "🌎️hub/🗿️artifact-authority/📇️native-openable-provider/🦀️.rs"
    text = live(prov_rel)
    text = sub(text, "    preview: fn(&str, &OperationContext<'_>) -> Result<Vec<NativeCodecBinding>, AuthorityError>,\n", "    preview: fn(&'static str, &str, &OperationContext<'_>) -> Result<Vec<NativeCodecBinding>, AuthorityError>,\n", label="entry type")
    entries = re.search(r"Self \{ entries: &\[(.*)\] \}\n", text)
    assert entries
    hosts = "".join(', NativeCodecProviderEntryV1 { plugin_id: "%s", package_id: "semio:%s", preview: preview_stdio_bindings }' % (host, host) for host in fixture_hosts)
    new_entries = entries.group(1).rstrip()
    assert new_entries.endswith("preview: preview_vcs_bindings }")
    text = text.replace(entries.group(1), new_entries + hosts, 1)
    text = sub(text, "let bindings = (selected.preview)(version, context)?;", "let bindings = (selected.preview)(selected.plugin_id, version, context)?;", label="preview call")
    text = sub(text, "fn preview_stdio_bindings(version: &str, _context: &OperationContext<'_>) -> Result<Vec<NativeCodecBinding>, AuthorityError> {\n    Ok(NativeOpenableCatalogProviderV1::linked(version)?.into_bindings())\n}", "fn preview_stdio_bindings(plugin_id: &'static str, version: &str, _context: &OperationContext<'_>) -> Result<Vec<NativeCodecBinding>, AuthorityError> {\n    Ok(NativeOpenableCatalogProviderV1::linked(version)?.into_bindings_of(plugin_id))\n}", label="stdio preview")
    text = sub(text, "fn preview_gis_bindings(version: &str,", "fn preview_gis_bindings(_plugin_id: &'static str, version: &str,", label="gis")
    text = sub(text, "fn preview_vcs_bindings(version: &str,", "fn preview_vcs_bindings(_plugin_id: &'static str, version: &str,", label="vcs")
    text = sub(
        text,
        "    /// 🪢 Releases the complete vector only to the trusted catalog loader.\n    pub fn into_bindings(self) -> Vec<NativeCodecBinding> {\n        self.bindings\n    }\n",
        "    /// 🪢 Releases the complete vector only to the trusted catalog loader.\n    pub fn into_bindings(self) -> Vec<NativeCodecBinding> {\n        self.bindings\n    }\n\n    /// 🏠 Releases only the bindings issued under one owner identity: the catalog owner or one runtime host.\n    pub fn into_bindings_of(self, plugin_id: &str) -> Vec<NativeCodecBinding> {\n        self.bindings.into_iter().filter(|binding| binding.plugin_id() == plugin_id).collect()\n    }\n",
        label="bindings of",
    )
    text = sub(
        text,
        "        let mut factories = BTreeSet::new();\n        let mut descriptor_codecs = BTreeSet::new();\n        let mut artifact_schemas = BTreeSet::new();\n        let mut bindings = Vec::with_capacity(receipts.len());\n",
        "        let hosts = semio_hub_stdio_catalog::runtime_host_plugin_ids().map_err(provider_error)?;\n        let mut factories = BTreeSet::new();\n        let mut descriptor_codecs = BTreeSet::new();\n        let mut artifact_schemas = BTreeSet::new();\n        let mut bindings = Vec::with_capacity(receipts.len());\n",
        label="hosts local",
    )
    text = sub(
        text,
        "            if receipt.plugin_id != \"stdio\"\n                || receipt.package_id != \"semio:stdio\"\n",
        "            if !(receipt.plugin_id == \"stdio\" || hosts.contains(&receipt.plugin_id))\n                || receipt.package_id != format!(\"semio:{}\", receipt.plugin_id)\n",
        label="owner check",
    )
    text = sub(text, "semio_hub_stdio_catalog::validate_native_codec_artifact_kinds(&descriptor.manifest.artifact_kinds).map_err(provider_error)?;", "semio_hub_stdio_catalog::validate_owner_native_codec_artifact_kinds(&descriptor.manifest.artifact_kinds).map_err(provider_error)?;", label="owner kinds")
    text = sub(
        text,
        "semio_hub_stdio_catalog::validate_hosted_artifact_catalog_contributions(package.plugin_id, &descriptor.manifest.topic_contributions).map_err(provider_error)?;\n",
        "semio_hub_stdio_catalog::validate_hosted_artifact_catalog_contributions(package.plugin_id, &descriptor.manifest.topic_contributions).map_err(provider_error)?;\n            semio_hub_stdio_catalog::validate_hosted_native_codec_artifact_kinds(package.plugin_id, &descriptor.manifest.artifact_kinds).map_err(provider_error)?;\n",
        label="host kinds",
    )
    text = sub(text, "/// 🧮 Counts the current complete schema-qualified stdio, GIS and VCS factory closure.", "/// 🧮 Counts the current complete schema-qualified stdio (owner and runtime hosts), GIS and VCS factory closure.", label="count doc")
    put(prov_rel, text)

    fleet_rel = HUB + "/🧪️tests/🚢️shipped-fleet/🦀️.rs"
    text = live(fleet_rel)
    text = sub(
        text,
        '        assert!(package.descriptor.manifest.artifact_kinds.is_empty(), "{} owns no artifact kind", package.id);\n',
        '        let published = package.descriptor.manifest.artifact_kinds.iter().map(|kind| kind.id.clone()).collect::<BTreeSet<_>>();\n'
        '        let native = semio_hub_stdio_catalog::hosted_native_codec_artifact_kinds(package.id).expect("hosted native codec kinds").into_iter().map(|kind| kind.id).collect::<BTreeSet<_>>();\n'
        '        assert_eq!(published, native, "{} publishes exactly the native kinds of the artifacts it hosts", package.id);\n',
        label="fleet kinds",
    )
    text = sub(text, "/// 🪪️ LAW (describe side of hosting, p15): every stdio FAMILY package owns no artifact kind and its descriptor hosts every", "/// 🪪️ LAW (describe side of hosting, p15): every stdio FAMILY package publishes only the native kinds of the artifacts it runs and its descriptor hosts every", label="fleet doc")
    put(fleet_rel, text)

    ptest_rel = "🌎️hub/🗿️artifact-authority/📇️native-openable-provider/🧪️tests/🔬️unit/🦀️.rs"
    text = live(ptest_rel)
    text = sub(
        text,
        "let counts = [(\"stdio\", \"semio:stdio\", semio_hub_stdio_catalog::live_native_codec_factory_receipts().unwrap().len()),",
        "let counts = [(\"stdio\", \"semio:stdio\", semio_hub_stdio_catalog::live_native_codec_factory_receipts().unwrap().iter().filter(|receipt| receipt.plugin_id == \"stdio\").count()),",
        label="provider test",
    )
    text += (
        "\n#[test]\nfn the_linked_provider_table_covers_the_catalog_owner_and_every_runtime_host_exactly_once() {\n"
        "    let providers = NativeCodecProviderSetV1::linked();\n"
        "    let control = SelectionControl { cancelled: false, now_ms: 0 };\n"
        "    let context = OperationContext::new(u64::MAX, semio_hub_artifact_authority::AuthorityLimits::maximum(), &control);\n"
        "    let all = semio_hub_stdio_catalog::live_native_codec_factory_receipts().unwrap();\n"
        "    let mut previewed = 0;\n"
        "    for plugin_id in std::iter::once(\"stdio\").chain(semio_hub_stdio_catalog::runtime_host_plugin_ids().unwrap()) {\n"
        "        let bindings = providers.preview(plugin_id, &format!(\"semio:{plugin_id}\"), env!(\"CARGO_PKG_VERSION\"), &context).expect(\"linked owner\");\n"
        "        assert_eq!(bindings.len(), all.iter().filter(|receipt| receipt.plugin_id == plugin_id).count(), \"{plugin_id}\");\n"
        "        previewed += bindings.len();\n"
        "    }\n"
        "    assert_eq!(previewed, all.len());\n}\n"
    )
    put(ptest_rel, text)


def main():
    if os.path.exists(S):
        shutil.rmtree(S)
    os.makedirs(S)
    lane = lane_rows()
    assert len(lane) == 36, len(lane)
    artifact_crates(lane)
    generator_edits()
    test_edits(lane)
    rust_edits(lane)
    longest = max(len(os.path.join(S, rel)) for rel in staged)
    put("📋️files.txt", "\n".join(sorted(staged)) + "\n")
    print("staged %d files, longest stage path %d chars" % (len(staged), longest))
    live_longest = max(len(rel) for rel in staged)
    print("longest repo-relative path %d chars" % live_longest)


main()
