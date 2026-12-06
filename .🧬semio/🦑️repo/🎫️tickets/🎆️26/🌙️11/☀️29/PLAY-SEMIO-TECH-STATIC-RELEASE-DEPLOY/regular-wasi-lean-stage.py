#!/usr/bin/env python3
import hashlib, json, os, re, shutil, subprocess, sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[7]
STAGE = Path(__file__).resolve().parent / "🗑️generated" / "w"
PROFILE = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile/"
SCHEMA = PROFILE + "🧬️schema/🔣️.json"
TESTS = PROFILE + "🧪️tests/"
CORPUS = TESTS + "🔣️.json"
CORPUS_TS = TESTS + "🟦️.ts"
PARTITION = TESTS + "🪓️pass-partition/🔣️.json"
NEW_DIR = TESTS + "🪶️regular-wasi-lean/"
NEW_FIXTURE = NEW_DIR + "🔣️.json"
NEW_TEST = NEW_DIR + "🟦️.ts"
HISTORY = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🚪️launcher/🏷️history-profile/🧪️tests/🔣️.json"
HISTORY_TS = HISTORY[: -len("🔣️.json")] + "🟦️.ts"
CONSUMPTION_JSON = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile/🧪️tests/📥️consumption/🔣️.json"
CONSUMPTION_TS = PROFILE + "🧪️tests/📥️consumption/🟦️.ts"
CONSTRAINTS = PROFILE + "📋️constraints/🔣️.json"
CONSUMPTION = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/📥️dependencies/🧪️tests/📥️consumption/🟦️.ts"
PROFILE_TS = PROFILE + "🟦️.ts"
PEAK = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/🪪️peak-profile/🧪️tests/🟦️.ts"
CHECKOUT = [SCHEMA, PROFILE_TS, CORPUS, CORPUS_TS, PARTITION, HISTORY, HISTORY_TS, PEAK, CONSUMPTION, CONSUMPTION_JSON, CONSUMPTION_TS]
HUB = "🌎️hub/🧩️compositions/"
PDF14 = "semio-hub-stdio-pdf-1-4-component"
EMOJI = chr(0x1F9F7) + chr(0xFE0F)

REGULAR = """animate architect bim block dag draw forms imperative layout lowpoly mathematical norm-energy note raster reasoning remodel
sequence shooting stdio-bim stdio-binary stdio-cad stdio-image stdio-media stdio-mesh stdio-office stdio-pdf stdio-semio trinity vcs wfc writer""".split()
REGULAR = ["semio-hub-" + name + "-component" for name in REGULAR]
FIRST = ["cad", "energy", "fem", "flow", "gis", "norm", "norm-eurocode", "norm-eurocode-materials", "norm-eurocode-structural", "playbook", "procedural", "process", "puzzle", "sourcing", "space", "stdio"]
FIRST = ["semio-hub-" + name + "-component" for name in FIRST]
OTHERS = ["semio-hub-demonstrator-component", "semio-hub-stdio-text-component"]
UNLISTED = [PDF14, "semio-hub-stdio-pdf-1-7-editors-component", "semio-hub-stdio-pdf-1-7-viewers-component"]
ISOLATED = [
    "semio-s-plugin-flow-bim-component", "semio-s-plugin-flow-list-component", "semio-s-plugin-flow-brep-component", "semio-s-plugin-flow-dictionary-component",
    "semio-s-plugin-flow-text-component", "semio-s-plugin-flow-primitive-component", "semio-s-plugin-flow-draw-component", "semio-s-plugin-flow-logic-component",
    "semio-s-plugin-flow-math-component", "semio-s-plugin-process-metal-component", "semio-s-plugin-process-robotic-component", "semio-s-plugin-process-concrete-component",
    "semio-s-plugin-process-wood-component", "semio-s-plugin-cad-aec-structure-component", "semio-s-plugin-cad-aec-building-component", "semio-s-plugin-cad-spatial-shape-component",
    "semio-s-plugin-cad-aec-energy-component", "semio-s-plugin-playbook-procedural-component", "semio-s-plugin-imperative-control-component", "semio-s-plugin-imperative-text-component",
    "semio-s-plugin-imperative-effect-component", "semio-s-plugin-imperative-logic-component", "semio-s-plugin-imperative-math-component", "semio-s-plugin-sourcing-slabs-component",
    "semio-s-plugin-sourcing-windows-component", "semio-s-plugin-sourcing-beams-component",
]


def sub(text, old, new):
    assert text.count(old) == 1, (text.count(old), old[:100])
    return text.replace(old, new)


def flip_after(text, anchor, old, new, window=500):
    assert text.count(anchor) == 1, anchor
    start = text.index(anchor)
    end = start + window
    segment = text[start:end]
    assert segment.count(old) >= 1, (anchor, old)
    first = segment.index(old)
    return text[: start + first] + new + text[start + first + len(old):]


def indented(value):
    return json.dumps(value, indent=2, ensure_ascii=False).replace("\n", "\n" + " " * 8)


def schema_edits(text):
    live = json.loads(text)["definitions"]["PolicyProtocol"]["const"]["leanCompositions"]
    assert live["release"] == sorted(live["release"]) and len(live["release"]) == 19 and len(live["prototype"]) == 25, (len(live["release"]), len(live["prototype"]))
    links = {"release": {"default": "lean", "thin": []}, "prototype": {"default": "thin", "lean": live["prototype"]}}
    return sub(text, '"leanCompositions": ' + indented(live), '"componentLinks": ' + indented(links))


def profile_ts_edits(text):
    text = sub(
        text,
        "/** 🪶 Identifies packages covered by the authored lean component profile. */\nexport function usesLeanCargoComponentProfileV1(mode:CargoProfilePolicyRequestV1[\"mode\"],name:string):boolean{\n const packages:readonly string[]=protocol.leanCompositions[mode];\n return packages.includes(name);\n}",
        "type ComponentLinksV1=Readonly<{default:\"lean\"|\"thin\";thin?:readonly Readonly<{package:string;reason:string}>[];lean?:readonly string[]}>;\n\n/** 🪶 Whether a component links lean: the authored default of its mode, flipped only by a listed exception (a thin opt-out with its reason, or a lean opt-in). */\nexport function usesLeanCargoComponentProfileV1(mode:CargoProfilePolicyRequestV1[\"mode\"],name:string):boolean{\n const links=protocol.componentLinks[mode] as unknown as ComponentLinksV1,listed=(links.thin?.map(row=>row.package)??links.lean??[]).includes(name);\n return links.default===\"lean\"?!listed:listed;\n}",
    )
    return text


def corpus_edits(text):
    text = sub(
        text,
        '{"name":"release-raster-regular","request":{"version":1,"mode":"release","target":"wasm32-wasip2","producer":"artifact","operation":"build","compositions":["semio-hub-raster-component"]},"role":"component","optLevel":"s","debug":0,"lto":"thin"},',
        '{"name":"release-raster-lean","request":{"version":1,"mode":"release","target":"wasm32-wasip2","producer":"artifact","operation":"build","compositions":["semio-hub-raster-component"]},"role":"component","optLevel":"s","debug":0,"lto":"off"},',
    )
    text = sub(
        text,
        '{"name":"release-stdio-bim","request":{"version":1,"mode":"release","target":"wasm32-wasip2","producer":"artifact","operation":"build","compositions":["semio-hub-stdio-bim-component"]},"role":"component","optLevel":"s","debug":0,"lto":"thin"},',
        '{"name":"release-stdio-bim","request":{"version":1,"mode":"release","target":"wasm32-wasip2","producer":"artifact","operation":"build","compositions":["semio-hub-stdio-bim-component"]},"role":"component","optLevel":"s","debug":0,"lto":"off"},',
    )
    text = flip_after(text, '"name": "release-office-component"', '"lto": "thin"', '"lto": "off"')
    text = sub(
        text,
        '{ "compositions": ["semio-hub-norm-energy-component", "semio-hub-bim-component"], "lto": "thin" }',
        '{ "compositions": ["semio-hub-norm-energy-component", "' + PDF14 + '"], "lto": "off" }',
    )
    return sub(
        text,
        '"compositions":["semio-hub-stdio-pdf-component","semio-hub-stdio-pdf-1-4-component","semio-hub-stdio-pdf-1-7-editors-component","semio-hub-stdio-pdf-1-7-viewers-component","semio-hub-space-component","semio-hub-stdio-component"]},"role":"component","optLevel":"s","debug":0,"lto":"thin"},',
        '"compositions":["semio-hub-stdio-pdf-component","semio-hub-stdio-pdf-1-4-component","semio-hub-stdio-pdf-1-7-editors-component","semio-hub-stdio-pdf-1-7-viewers-component","semio-hub-space-component","semio-hub-stdio-component"]},"role":"component","optLevel":"s","debug":0,"lto":"off"},',
    )


ORACLE = """const links=schema.definitions.PolicyProtocol.const.componentLinks;
const leanOracle=(db:Database,mode:string,compositions:readonly string[])=>{
 const exceptions=mode==="release"?(links.release.thin as readonly {package:string}[]).map(row=>row.package):links.prototype.lean,base=mode==="release"?links.release.default:links.prototype.default;
 return (db.query("select case when ?1='lean' then (case when exists(select 1 from json_each(?2) c join json_each(?3) t on t.value=c.value) then 'thin' else 'off' end) else (case when exists(select 1 from json_each(?2) c where not exists(select 1 from json_each(?3) a where a.value=c.value)) then 'thin' else 'off' end) end lto").get(base,JSON.stringify(compositions),JSON.stringify(exceptions)) as {lto:string}).lto;
};"""


def corpus_ts_edits(text):
    compile_line = 'const compile=(name:keyof typeof schema.definitions)=>new Ajv({strict:true}).compile({...schema,$ref:"#/definitions/"+name});'
    text = sub(text, compile_line, compile_line + "\n" + ORACLE)
    text = sub(
        text,
        'allowed=schema.definitions.PolicyProtocol.const.leanCompositions[request.mode as "prototype"|"release"],oracle=db.query("select case when exists(select 1 from json_each(?1) c where not exists(select 1 from json_each(?2) a where a.value=c.value)) then \'thin\' else \'off\' end lto").get(JSON.stringify(request.compositions),JSON.stringify(allowed))as{lto:string};',
        'oracle={lto:leanOracle(db,request.mode,request.compositions!)};',
    )
    text = sub(text, 'expect(schema.definitions.PolicyProtocol.const.leanCompositions.release).toContain("semio-hub-energy-component");', 'expect(schema.definitions.PolicyProtocol.const.componentLinks.release.default).toBe("lean");')
    text = sub(text, 'request(["semio-hub-energy-component","semio-hub-bim-component"]),owner).target.lto).toBe("thin");', 'request(["semio-hub-energy-component","semio-hub-bim-component"]),owner).target.lto).toBe("off");')
    text = sub(text, "schema.definitions.PolicyProtocol.const.leanCompositions.prototype).toContain(name)", "schema.definitions.PolicyProtocol.const.componentLinks.prototype.lean).toContain(name)")
    text = sub(text, " const allowed = schema.definitions.PolicyProtocol.const.leanCompositions.release;\n", "")
    return sub(
        text,
        """   const oracle = db.query("select case when exists(select value from json_each(?1) except select value from json_each(?2)) then 'thin' else 'off' end as lto").get(JSON.stringify(compositions), JSON.stringify(allowed)) as { lto: string };""",
        """   const oracle = { lto: leanOracle(db, "release", compositions) };""",
    )


def peak_edits(text):
    text = sub(text, "PolicyProtocol.const.leanCompositions.release[0]!", "PolicyProtocol.const.componentLinks.prototype.lean[0]!")
    text = sub(text, 'componentPeakProfilesV1("/repo","release",[pass([lean]),pass(["semio-hub-other-component"])])', 'componentPeakProfilesV1("/repo","prototype",[pass([lean]),pass(["semio-hub-other-component"])])')
    text = sub(text, 'settings["release-wasm"]', 'settings["prototype-component"]')
    return sub(text, 'componentPeakProfilesV1("/repo","release",[pass([lean])])', 'componentPeakProfilesV1("/repo","prototype",[pass([lean])])')


def partition_text(text):
    assert json.dumps(json.loads(text), indent=2, ensure_ascii=False) + "\n" == text
    new = {
        "selected": ["cad", "forms", "bim", "pdf14"],
        "workspaces": [
            {
                "root": "hub",
                "packages": {
                    "semio-hub-bim-component": "bim",
                    "semio-hub-cad-component": "cad",
                    "semio-hub-forms-component": "forms",
                    PDF14: "pdf14",
                    "semio-hub-stdio-component": "stdio",
                },
            },
            {"root": "extensions", "packages": {"semio-s-plugin-example-component": "example"}},
        ],
        "modes": {
            "release": [
                {"id": "release-00-lean", "lto": "off", "packages": ["semio-hub-bim-component", "semio-hub-cad-component", "semio-hub-forms-component", PDF14]},
            ],
            "prototype": [
                {"id": "prototype-00-lean", "lto": "off", "packages": ["semio-hub-bim-component", PDF14]},
                {"id": "prototype-00", "lto": "thin", "packages": ["semio-hub-cad-component", "semio-hub-forms-component"]},
            ],
        },
    }
    return json.dumps(new, indent=2, ensure_ascii=False) + "\n"


def history_edits(text):
    return sub(
        text,
        '  {"name":"release-thin","mode":"release","compositions":["semio-hub-stdio-pdf-component"],"lto":"thin","history":"release"},\n',
        "",
    )


def history_ts_edits(text):
    text = sub(text, "expect(rendered.plan.target.lto, row.name).toBe(row.lto);", "expect<unknown>(rendered.plan.target.lto, row.name).toBe(row.lto);")
    return sub(text, "admitted(compilerArgs,historyProfile,compilerEnvironment,", "admitted(graph,compilerArgs,historyProfile,compilerEnvironment,")


def constraint_rows(constraints, manifest):
    group = constraints["groups"][constraints["owners"][manifest]]
    rows = [{"origin": origin, "name": row["package"], "level": row["optLevel"]} for origin in ("native", "wasm") for row in group[origin]]
    return sorted(rows, key=lambda row: (row["origin"], row["name"]))


def consumption_json_edits(text, constraints_text):
    assert json.dumps(json.loads(text), indent=2, ensure_ascii=False) + "\n" == text
    value, constraints = json.loads(text), json.loads(constraints_text)
    lean = 0
    for row in value["rendering"]:
        request = row["request"]
        if request["mode"] == "release" and request["target"] == "wasm32-wasip2" and request.get("compositions") and row["target"]["lto"] == "thin":
            assert request["compositions"] == ["semio-hub-gis-component", "semio-hub-dag-component"], request
            row["target"]["lto"] = "off"
            lean += 1
    assert lean == 1, lean
    for owner in value["owners"]:
        rows = constraint_rows(constraints, owner["manifest"])
        owner["native"] = sum(row["origin"] == "native" for row in rows)
        owner["wasm"] = sum(row["origin"] == "wasm" for row in rows)
        owner["digest"] = hashlib.sha256(json.dumps(rows, separators=(",", ":"), ensure_ascii=False).encode("utf-8")).hexdigest()
    return json.dumps(value, indent=2, ensure_ascii=False) + "\n"


def consumption_ts_edits(text, groups, repository_rows):
    ordered = sorted(groups, key=lambda row: (row[0], row[1]))
    old = "{native:0,wasm:0,count:95},{native:48,wasm:51,count:1},{native:51,wasm:4,count:6},{native:51,wasm:52,count:1},{native:69,wasm:38,count:135}"
    new = ",".join("{native:%d,wasm:%d,count:%d}" % row for row in ordered)
    text = sub(text, old, new)
    return sub(text, "expect(before.length).toBe(103)", "expect(before.length).toBe(%d)" % repository_rows)


def dependencies_ts_edits(text):
    return sub(text, "expect({attempts,recoveries,result}).toEqual(oracle);", "expect<unknown>({attempts,recoveries,result}).toEqual(oracle);")


def fixture_text(prototype_thin):
    value = {
        "target": "wasm32-wasip2",
        "producer": "wasm-component",
        "operation": "build",
        "owner": "🌎️hub/Cargo.toml",
        "first": FIRST,
        "regular": REGULAR,
        "others": OTHERS,
        "unlisted": UNLISTED,
        "future": ["semio-hub-future-component", "semio-s-plugin-future-component"],
        "isolated": ISOLATED,
        "prototypeThin": prototype_thin,
        "lean": {"optLevel": "s", "debug": 0, "codegenUnits": 16, "lto": "off"},
        "thin": {"optLevel": "s", "debug": 0, "codegenUnits": 16, "lto": "thin"},
    }
    return json.dumps(value, indent=2, ensure_ascii=False) + "\n"


TEST_TS = '''import {{test,expect}} from "bun:test";
import {{Database}} from "bun:sqlite";
import TOML from "@iarna/toml";
import {{join}} from "node:path";
import {{componentPassPlanV1}} from "../../../../../⚡️caching/🦀️cargo/🟦️.ts";
import {{planCargoProfilePolicyV1,renderCargoProfileConfigurationV1,usesLeanCargoComponentProfileV1}} from "../../🟦️.ts";
import schema from "../../🧬️schema/🔣️.json" with {{type:"json"}};
import fixture from "./🔣️.json" with {{type:"json"}};

const protocol=schema.definitions.PolicyProtocol.const,owner={{kind:"repository",owner:fixture.owner}} as const;
const known=[...fixture.first,...fixture.regular,...fixture.others,...fixture.unlisted,...fixture.future,...fixture.isolated];
const request=(mode:string,compositions:string[])=>({{version:1,mode,target:fixture.target,producer:fixture.producer,operation:fixture.operation,compositions}});

/** {emoji} Release WASI components link lean by default; only a listed thin opt-out with a reason keeps ThinLTO, so a new component never stays thin silently. */
test("the release default is lean and every thin opt-out names a unique package with a reason",()=>{{
 const links=protocol.componentLinks;
 expect<unknown>(links.release.default).toBe("lean");
 expect<unknown>(links.prototype.default).toBe("thin");
 expect<unknown>(Object.keys(protocol)).not.toContain("leanCompositions");
 const thin=links.release.thin as readonly {{package:string;reason:string}}[];
 expect<unknown>(new Set(thin.map(row=>row.package)).size).toBe(thin.length);
 for(const row of thin){{expect<unknown>(row.package.length).toBeGreaterThan(0);expect<unknown>(row.reason.trim().length,row.package).toBeGreaterThan(0);}}
}});

test("every known and future release component selects the lean row alone and together, unless it is a listed thin opt-out",()=>{{
 const settings=protocol.settings,optOut=new Set((protocol.componentLinks.release.thin as readonly {{package:string}}[]).map(row=>row.package));
 for(const name of known){{
  const lean=!optOut.has(name),plan=planCargoProfilePolicyV1(request("release",[name]),owner);
  expect<unknown>(plan.target.lto,name).toBe(lean?fixture.lean.lto:fixture.thin.lto);
  expect<unknown>(usesLeanCargoComponentProfileV1("release",name),name).toBe(lean);
  if(lean){{expect<unknown>(plan.target).toEqual(settings["component-lean"]);expect<unknown>(plan.target.optLevel).toBe(fixture.lean.optLevel);expect<unknown>(plan.target.codegenUnits).toBe(fixture.lean.codegenUnits);expect<unknown>(plan.target.debug).toBe(fixture.lean.debug);}}
 }}
 const all=planCargoProfilePolicyV1(request("release",known),owner).target.lto;
 expect<unknown>(all).toBe(optOut.size?fixture.thin.lto:fixture.lean.lto);
 const {{selectors}}=renderCargoProfileConfigurationV1(request("release",fixture.regular),fixture.owner,"repository");
 expect<unknown>(TOML.parse(selectors.join("\\n"))).toMatchObject({{profile:{{release:{{lto:fixture.lean.lto,"opt-level":fixture.lean.optLevel,"codegen-units":fixture.lean.codegenUnits,debug:fixture.lean.debug}}}}}});
}});

test("the prototype default stays thin: roots without a prototype opt-in keep thin, and an oracle agrees with the planner",()=>{{
 const db=new Database(":memory:");
 try{{
  db.run("create table prototype(name text primary key)");
  for(const name of protocol.componentLinks.prototype.lean)db.query("insert into prototype values (?)").run(name);
  for(const name of fixture.prototypeThin){{
   expect<unknown>(db.query("select 1 from prototype where name = ?").get(name),name).toBeNull();
   expect<unknown>(planCargoProfilePolicyV1(request("prototype",[name]),owner).target.lto,name).toBe(fixture.thin.lto);
  }}
  for(const name of known){{
   const oracle=db.query("select case when exists(select 1 from prototype where name = ?1) then 'off' else 'thin' end lto").get(name) as {{lto:string}};
   expect<unknown>(planCargoProfilePolicyV1(request("prototype",[name]),owner).target.lto,name).toBe(oracle.lto);
  }}
 }}finally{{db.close();}}
}});

test("a selection-free release build keeps its thin row, and the release plan folds every Hub root into one lean pass",()=>{{
 expect<unknown>(planCargoProfilePolicyV1({{version:1,mode:"release",target:fixture.target,producer:fixture.producer,operation:fixture.operation}},owner).target.lto).toBe(fixture.thin.lto);
 const root=import.meta.dir,names=[...fixture.first,...fixture.regular,...fixture.others,...fixture.unlisted,fixture.future[0]!],manifest=join(root,"hub","Cargo.toml");
 const workspace={{manifest,packages:names,manifests:Object.fromEntries(names.map(name=>[name,join(root,"hub",name,"Cargo.toml")])),pluginIds:Object.fromEntries(names.map(name=>[name,name]))}};
 const {{passes}}=componentPassPlanV1(root,new Set(names),"release",[workspace]);
 expect<unknown>(passes.map(pass=>pass.id)).toEqual(["release-00-lean"]);
 expect<unknown>(passes[0]!.packages.map(row=>row.name).sort()).toEqual([...names].sort());
 expect<unknown>(planCargoProfilePolicyV1(request("release",names),owner).target.lto).toBe(fixture.lean.lto);
}});
'''


def build(read):
    out = {}
    out[SCHEMA] = schema_edits(read(SCHEMA))
    out[PROFILE_TS] = profile_ts_edits(read(PROFILE_TS))
    out[PEAK] = peak_edits(read(PEAK))
    out[CORPUS] = corpus_edits(read(CORPUS))
    out[CORPUS_TS] = corpus_ts_edits(read(CORPUS_TS))
    out[PARTITION] = partition_text(read(PARTITION))
    out[HISTORY] = history_edits(read(HISTORY))
    out[HISTORY_TS] = history_ts_edits(read(HISTORY_TS))
    constraints_text = (ROOT / CONSTRAINTS).read_text(encoding="utf-8")
    out[CONSUMPTION_JSON] = consumption_json_edits(read(CONSUMPTION_JSON), constraints_text)
    counts = {}
    for owner in json.loads(out[CONSUMPTION_JSON])["owners"]:
        counts[(owner["native"], owner["wasm"])] = counts.get((owner["native"], owner["wasm"]), 0) + 1
    out[CONSUMPTION_TS] = consumption_ts_edits(read(CONSUMPTION_TS), [(n, w, c) for (n, w), c in counts.items()], next(o["native"] + o["wasm"] for o in json.loads(out[CONSUMPTION_JSON])["owners"] if o["manifest"] == "Cargo.toml"))
    out[CONSUMPTION] = dependencies_ts_edits(read(CONSUMPTION))
    schema = json.loads(out[SCHEMA])["definitions"]["PolicyProtocol"]["const"]["componentLinks"]
    prototype = set(schema["prototype"]["lean"])
    prototype_thin = [name for name in REGULAR if name not in prototype]
    assert len(prototype_thin) == 24, len(prototype_thin)
    out[NEW_FIXTURE] = fixture_text(prototype_thin)
    out[NEW_TEST] = TEST_TS.format(emoji=EMOJI)
    return out


def oracle(schema, mode, names):
    row = schema[mode]
    if row["default"] == "lean":
        thin = {item["package"] for item in row["thin"]}
        return "thin" if names and any(name in thin for name in names) else "off"
    return "off" if names and all(name in set(row["lean"]) for name in names) else "thin"


def walk(base, suffixes):
    for directory, names, files in os.walk(base):
        names[:] = [name for name in names if name not in ("node_modules", "target", ".cache")]
        for file in files:
            if file.endswith(suffixes):
                yield Path(directory) / file


def hub_packages():
    found = set()
    for path in walk(ROOT / HUB, ("Cargo.toml",)):
        if path.name != "Cargo.toml":
            continue
        match = re.search(r'^name\s*=\s*"([^"]+)"', path.read_text(encoding="utf-8"), re.M)
        if match:
            found.add(match.group(1))
    return found


def verify(out):
    for rel, text in out.items():
        if rel.endswith(".json"):
            json.loads(text)
        assert len(str(STAGE / "tree" / rel)) < 256, rel
    assert "leanCompositions" not in out[SCHEMA]
    schema = json.loads(out[SCHEMA])["definitions"]["PolicyProtocol"]["const"]["componentLinks"]
    assert schema["release"] == {"default": "lean", "thin": []}
    assert schema["prototype"]["default"] == "thin" and len(schema["prototype"]["lean"]) == 25
    assert len(REGULAR) == 31 and len(FIRST) == 16 and len(ISOLATED) == 26
    assert all(name in schema["prototype"]["lean"] for name in UNLISTED)
    for name in REGULAR + FIRST + OTHERS + UNLISTED + ISOLATED:
        assert oracle(schema, "release", [name]) == "off", name
    found = hub_packages()
    missing = [name for name in REGULAR + FIRST + OTHERS + UNLISTED if name not in found]
    assert not missing, missing
    corpus = json.loads(out[CORPUS])
    for case in corpus["policyCases"]:
        compositions = case["request"].get("compositions")
        if compositions and case["request"]["target"] == "wasm32-wasip2" and "lto" in case:
            assert case["lto"] == oracle(schema, case["request"]["mode"], compositions), case["name"]
    for case in corpus["normReleaseLinks"]:
        assert case["lto"] == oracle(schema, "release", case["compositions"]), case
    for case in json.loads(out[HISTORY]):
        assert case["lto"] == oracle(schema, case["mode"], case["compositions"]), case["name"]
    partition = json.loads(out[PARTITION])
    names = {name: plugin for workspace in partition["workspaces"] for name, plugin in workspace["packages"].items()}
    for mode, passes in partition["modes"].items():
        seen = []
        for row in passes:
            assert row["lto"] == oracle(schema, mode, row["packages"]), row["id"]
            assert row["id"].endswith("-lean") == (row["lto"] == "off")
            seen += row["packages"]
        assert sorted(seen) == sorted(name for name, plugin in names.items() if plugin in partition["selected"])
        order = [name for name in names if name in seen]
        flat = [name for row in sorted(passes, key=lambda r: not r["id"].endswith("-lean")) for name in row["packages"]]
        assert flat == [name for lean in (True, False) for name in order if (oracle(schema, mode, [name]) == "off") == lean]
    fixture = json.loads(out[NEW_FIXTURE])
    for name in fixture["prototypeThin"]:
        assert name not in schema["prototype"]["lean"]
    for rel in (SCHEMA, PROFILE_TS, CORPUS_TS, PEAK):
        assert "leanCompositions" not in out[rel], rel
    emojis = [EMOJI]
    base = ROOT / PROFILE
    for path in walk(base, (".ts", ".json", ".rs")):
        text = path.read_text(encoding="utf-8")
        for e in emojis:
            assert e not in text, (e, path)
    assert (base / "🧪️tests" / "🪶️regular-wasi-lean").exists() is False
    test = out[NEW_TEST]
    assert test.count("{") == test.count("}") and test.count("(") == test.count(")")
    for rel in (CORPUS, PARTITION, SCHEMA):
        assert (ROOT / rel).exists()
    for marker in ("../../../../../⚡️caching/🦀️cargo/🟦️.ts", "../../🟦️.ts", "../../🧬️schema/🔣️.json"):
        target = (ROOT / NEW_DIR / marker.replace("/🟦️.ts", "/🟦️.ts")).resolve()
        assert target.exists(), target


def main():
    dry = "--dry" in sys.argv
    if dry:
        out = build(lambda rel: (ROOT / rel).read_text(encoding="utf-8"))
        verify(out)
        print(f"dry run ok: {len(out)} files")
        return
    if STAGE.exists():
        shutil.rmtree(STAGE)
    subprocess.run(["repo", "land", "checkout", str(STAGE), *CHECKOUT], cwd=ROOT, check=True)
    out = build(lambda rel: (STAGE / "tree" / rel).read_text(encoding="utf-8"))
    verify(out)
    for rel, text in out.items():
        target = STAGE / "tree" / rel
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(text, encoding="utf-8")


if __name__ == "__main__":
    main()
