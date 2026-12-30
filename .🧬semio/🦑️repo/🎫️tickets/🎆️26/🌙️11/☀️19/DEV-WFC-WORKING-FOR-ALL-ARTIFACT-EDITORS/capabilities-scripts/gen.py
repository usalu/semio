import json, os
ROOT=os.path.expanduser('~/.cache/semio-wfc/tree2/✏️s/🔌️plugins/🀄️wfc/🗿️artifacts')
S='/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor'
def put(p,t):
    os.makedirs(os.path.dirname(p),exist_ok=True)
    open(p,'w',encoding='utf-8').write(t)

def splitmix(s):
    m=(1<<64)-1
    z=(s+0x9E3779B97F4A7C15)&m
    z=((z^(z>>30))*0xBF58476D1CE4E5B9)&m
    z=((z^(z>>27))*0x94D049BB133111EB)&m
    return (z^(z>>31))>>11
assert splitmix(0)==0xe220a8397b1dcdaf>>11

ARTS={
 '◻️2d':dict(n='wfc2d',snap='Wfc2dSnapshot',mut='Wfc2dMutation',tile='Wfc2dTile',rule='Wfc2dRule',linked=False,indexed=False),
 '🧱️grid3d':dict(n='grid3d',snap='Grid3dSnapshot',mut='Grid3dMutation',tile='Grid3dTile',rule='Grid3dRule',linked='Grid3dTileMedia',indexed=False),
 '🧊️3d':dict(n='wfc3d',snap='Wfc3dSnapshot',mut='Wfc3dMutation',tile='Tile',rule='GraphRule',linked='TileMedia3d',indexed=True),
}

def rust(a):
    k=ARTS[a]
    linked=k['linked']
    imports=f"use crate::schema::snapshot::{{{', '.join(sorted([k['rule'],k['tile']]+([linked] if linked else [])))}}};"
    if k['indexed']:
        imports=f"use crate::schema::snapshot::{{canonical_rule_index, canonical_tile_index, {', '.join(sorted([k['rule'],k['tile'],linked]))}}};"
    copy_tile=f"{k['tile']} {{ id: id.clone(), label: Some(label), ..tile.clone() }}"
    create_tile=f"create_tile(canonical_tile_index(document, &id), {copy_tile})" if k['indexed'] else f"create_tile({copy_tile})"
    copy_rule=f"{k['rule']} {{ id: rule_id.clone(), tile_a_id: tile_a_id.to_string(), tile_b_id: tile_b_id.to_string(), ..rule.clone() }}"
    create_rule=f"create_rule(canonical_rule_index(document, &rule_id), {copy_rule})" if k['indexed'] else f"create_rule({copy_rule})"
    refusal="""
/// 🚫️ Why a tile cannot be duplicated.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DuplicateRefusal {
    /// The document declares no tile of this id.
    Unknown,
""" + ("""    /// The tile's mesh is a linked child document, which only one tile may name.
    LinkedMesh,
""" if linked else "") + "}\n"
    guard=f"""    if matches!(tile.media, {linked}::MeshChild {{ .. }}) {{
        return Err(DuplicateRefusal::LinkedMesh);
    }}
""" if linked else ""
    return f"""//! 👯️ Duplicate tile: a second tile with the look, weight and rules of the first, as the mutations of ONE undo step.

use crate::mutations::{{create_rule, create_tile}};
{imports}
use crate::{{{k['mut']}, {k['snap']}}};
use std::collections::BTreeSet;
{refusal}
/// 🔢️ `base`, `separator` and the first number from 2 that names nothing taken.
fn numbered(base: &str, separator: char, taken: impl Fn(&str) -> bool) -> String {{
    let mut number = 2usize;
    loop {{
        let candidate = format!("{{base}}{{separator}}{{number}}");
        if !taken(&candidate) {{
            return candidate;
        }}
        number += 1;
    }}
}}

/// 👯️ The rows that add a copy of `source`: the tile under the next free id and label, then every rule that names `source` once per way of putting the copy where `source` stands, so the copy is allowed exactly where the original is.
pub fn duplicate_tile(document: &{k['snap']}, source: &str) -> Result<Vec<{k['mut']}>, DuplicateRefusal> {{
    let tile = document.tiles.iter().find(|tile| tile.id == source).ok_or(DuplicateRefusal::Unknown)?;
{guard}    let ids: BTreeSet<&str> = document.tiles.iter().map(|tile| tile.id.as_str()).collect();
    let labels: BTreeSet<&str> = document.tiles.iter().filter_map(|tile| tile.label.as_deref()).chain(ids.iter().copied()).collect();
    let id = numbered(source, '-', |candidate| ids.contains(candidate));
    let label = numbered(tile.label.as_deref().unwrap_or(source), ' ', |candidate| labels.contains(candidate));
    let mut rows = vec![{create_tile}];
    let mut rule_ids: BTreeSet<String> = document.rules.iter().map(|rule| rule.id.clone()).collect();
    for rule in &document.rules {{
        let sides = |side: &'_ str| if side == source {{ vec![source.to_string(), id.clone()] }} else {{ vec![side.to_string()] }};
        for tile_a_id in sides(&rule.tile_a_id) {{
            for tile_b_id in sides(&rule.tile_b_id) {{
                if tile_a_id == rule.tile_a_id && tile_b_id == rule.tile_b_id {{
                    continue;
                }}
                let base = format!("{{}}-{{id}}", rule.id);
                let rule_id = if rule_ids.contains(&base) {{ numbered(&base, '-', |candidate| rule_ids.contains(candidate)) }} else {{ base }};
                rule_ids.insert(rule_id.clone());
                rows.push({create_rule});
            }}
        }}
    }}
    Ok(rows)
}}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
"""

def rust_fixed(a):
    return rust(a).replace("let sides = |side: &'_ str| if","let sides = |side: &str| if").replace("tile_a_id: tile_a_id.to_string(), tile_b_id: tile_b_id.to_string()","tile_a_id: tile_a_id.clone(), tile_b_id: tile_b_id.clone()")

# ---- fixtures
def fixture(a):
    k=ARTS[a]
    n=k['n']
    if n=='wfc2d':
        look=lambda c:{"Bitmap":{"width":1,"height":1,"palette":[{"r":c,"g":2,"b":3,"a":255}],"pixels":"AA=="}}
        tiles=[{"id":"door","label":"Door","weight":2.5,"media":look(10)},{"id":"roof","weight":1,"media":look(20)},{"id":"wall","label":"Door 2","weight":1,"media":look(30)}]
        rule=lambda i,x,y,al=True,**e:dict(id=i,tileAId=x,tileBId=y,allowed=al,**e)
        rules=[rule("a","door","wall",relation="adjacent"),rule("b","roof","door",False),rule("c","door","door"),rule("d","wall","roof")]
        doc={"schema":"s.wfc.wfc2d","seed":1,"solver":{"heuristic":"weighted-entropy","restart":{"kind":"never"},"maxAttempts":1},"slots":[],"edges":[],"tiles":tiles,"rules":rules}
    elif n=='grid3d':
        mesh=lambda c:{"kind":"mesh","mesh":{"positions":[0,0,0,1,0,0,0,1,0],"indices":[0,1,2],"color":{"r":c,"g":2,"b":3,"a":255}}}
        doc=None
    else:
        doc=None
    return doc

# ================= content =================
def mesh3(n,c):
    if n=='grid3d':
        return {"kind":"mesh","mesh":{"positions":[0,0,0,1,0,0,0,1,0],"indices":[0,1,2],"color":{"r":c,"g":2,"b":3,"a":255}}}
    return {"kind":"mesh","positions":[0,0,0,1,0,0,0,1,0],"indices":[0,1,2],"color":{"r":c,"g":2,"b":3,"a":255}}

def document(n):
    if n=='wfc2d':
        look=lambda c:{"Bitmap":{"width":1,"height":1,"palette":[{"r":c,"g":2,"b":3,"a":255}],"pixels":"AA=="}}
        def rule(i,x,y,allowed=True,relation=None):
            r={"id":i,"tileAId":x,"tileBId":y}
            if relation: r["relation"]=relation
            r["allowed"]=allowed
            return r
        rules=[rule("a","door","wall",relation="adjacent"),rule("b","roof","door",False),rule("c","door","door"),rule("c-door-3","roof","roof"),rule("d","wall","roof")]
    else:
        look=lambda c:mesh3(n,c)
        def rule(i,x,y,allowed=True,relation=None):
            if n=='grid3d':
                return {"id":i,"tileAId":x,"tileBId":y,"direction":relation or "RIGHT","allowed":allowed}
            r={"id":i,"tileAId":x,"tileBId":y}
            if relation: r["relation"]=relation
            r["allowed"]=allowed
            return r
        rel="TOP" if n=='grid3d' else "above"
        rules=[rule("a","door","wall",relation=rel),rule("b","roof","door",False),rule("c","door","door"),rule("c-door-3","roof","roof"),rule("d","wall","roof")]
    tiles=[{"id":"door","label":"Door","weight":2.5,"media":look(10)},
           {"id":"door-2","label":"Window","weight":1.5,"media":look(40)},
           {"id":"roof","weight":1.5,"media":look(20)},
           {"id":"wall","label":"Door 2","weight":1.5,"media":look(30)}]
    return {"tiles":tiles,"rules":rules}

def model(doc,source):
    tile=next((t for t in doc["tiles"] if t["id"]==source),None)
    if tile is None: return None
    def free(base,sep,taken):
        n=2
        while f"{base}{sep}{n}" in taken: n+=1
        return f"{base}{sep}{n}"
    ids={t["id"] for t in doc["tiles"]}
    labels={t["label"] for t in doc["tiles"] if "label" in t}|ids
    new=free(source,"-",ids)
    copy=dict(tile,id=new,label=free(tile.get("label",source)," ",labels))
    seen={r["id"] for r in doc["rules"]}
    rules=[]
    for r in doc["rules"]:
        for a in ([source,new] if r["tileAId"]==source else [r["tileAId"]]):
            for b in ([source,new] if r["tileBId"]==source else [r["tileBId"]]):
                if (a,b)==(r["tileAId"],r["tileBId"]): continue
                base=f"{r['id']}-{new}"
                i=free(base,"-",seen) if base in seen else base
                seen.add(i)
                rules.append(dict(r,id=i,tileAId=a,tileBId=b))
    return {"tile":copy,"rules":rules}

def fixture(a):
    k=ARTS[a]; n=k['n']
    doc=document(n)
    cases=[]
    for name,src in [("a labelled tile with rules on either side and with itself","door"),("a tile without a label takes its id","roof"),("a label that is taken moves on to the next number","door-2"),("an unknown tile is refused","nobody")]:
        case={"name":name,"command":{"id":src}}
        m=model(doc,src)
        case.update(m if m else {"refused":"unknown"})
        cases.append(case)
    if k['linked']:
        cases.append({"name":"a tile with a linked mesh is refused","command":{"id":"wall"},"linkedMesh":"wall","refused":"linked-mesh"})
    return {"document":doc,"cases":cases}

def schema(a):
    k=ARTS[a]; n=k['n']
    ref={"type":"string","minLength":1}
    rule_props={"id":ref,"tileAId":ref,"tileBId":ref,"allowed":{"type":"boolean"}}
    required=["id","tileAId","tileBId","allowed"]
    if n=='grid3d':
        rule_props["direction"]={"enum":["LEFT","RIGHT","FRONT","BACK","BOTTOM","TOP"]}; required.append("direction")
    else:
        rule_props["relation"]={"type":"string"}
    refused=["unknown"]+(["linked-mesh"] if k['linked'] else [])
    command={"type":"object","required":["id"],"additionalProperties":False,"properties":{"id":{"type":"string","description":"The tile to copy; blank means the selected one."}}}
    return {
      "$schema":"http://json-schema.org/draft-07/schema#",
      "title":f"{n} duplicate-tile",
      "description":"The duplicate-tile command and the fixture of its effect: one create-tile row and the create-rule rows that let the copy stand wherever the original may, as one undo step.",
      "type":"object","required":["document","cases"],"additionalProperties":False,
      "definitions":{
        "command":command,
        "tile":{"type":"object","required":["id","weight","media"],"additionalProperties":False,"properties":{"id":ref,"label":ref,"weight":{"type":"number","exclusiveMinimum":0},"media":{"type":"object"}}},
        "rule":{"type":"object","required":required,"additionalProperties":False,"properties":rule_props}},
      "properties":{
        "document":{"type":"object","required":["tiles","rules"],"additionalProperties":False,"properties":{"tiles":{"type":"array","items":{"$ref":"#/definitions/tile"}},"rules":{"type":"array","items":{"$ref":"#/definitions/rule"}}}},
        "cases":{"type":"array","minItems":1,"items":{"type":"object","required":["name","command"],"additionalProperties":False,"properties":{"name":ref,"command":{"$ref":"#/definitions/command"},"linkedMesh":ref,"refused":{"enum":refused},"tile":{"$ref":"#/definitions/tile"},"rules":{"type":"array","items":{"$ref":"#/definitions/rule"}}},"oneOf":[{"required":["refused"]},{"required":["tile","rules"]}]}}}}

def ts_test(a):
    return '''/** 🧪️ Independent model of duplicate-tile checked against `🧫️fixtures/👯️duplicate-tile.json`, whose shape ajv validates against `🧬️schema/🔣️.json`. */
import Ajv from "ajv";
import { expect, test } from "bun:test";
import schema from "../../🧬️schema/🔣️.json";
import fixture from "../🧫️fixtures/👯️duplicate-tile.json";

type Tile = { id: string; label?: string; weight: number; media: object };
type Rule = { id: string; tileAId: string; tileBId: string; allowed: boolean };
type Case = { name: string; command: { id: string }; linkedMesh?: string; refused?: string; tile?: Tile; rules?: Rule[] };
const tiles = fixture.document.tiles as Tile[];
const rules = fixture.document.rules as Rule[];

const free = (base: string, separator: string, taken: Set<string>): string => {
  let number = 2;
  while (taken.has(`${base}${separator}${number}`)) number += 1;
  return `${base}${separator}${number}`;
};

const duplicate = (source: string, linked?: string): Partial<Case> => {
  const tile = tiles.find((row) => row.id === source);
  if (!tile) return { refused: "unknown" };
  if (source === linked) return { refused: "linked-mesh" };
  const ids = new Set(tiles.map((row) => row.id));
  const id = free(source, "-", ids);
  const label = free(tile.label ?? source, " ", new Set([...ids, ...tiles.flatMap((row) => (row.label ? [row.label] : []))]));
  const seen = new Set(rules.map((row) => row.id));
  const sides = (side: string): string[] => (side === source ? [source, id] : [side]);
  const copies = rules.flatMap((rule) =>
    sides(rule.tileAId)
      .flatMap((tileAId) => sides(rule.tileBId).map((tileBId) => ({ tileAId, tileBId })))
      .filter((pair) => pair.tileAId !== rule.tileAId || pair.tileBId !== rule.tileBId)
      .map((pair) => {
        const base = `${rule.id}-${id}`;
        const copy = seen.has(base) ? free(base, "-", seen) : base;
        seen.add(copy);
        return { ...rule, ...pair, id: copy };
      }),
  );
  return { tile: { ...tile, id, label }, rules: copies };
};

test("the fixture follows the duplicate-tile schema", () => {
  const validate = new Ajv({ allErrors: true, strict: false }).compile(schema);
  expect(validate(fixture), JSON.stringify(validate.errors)).toBe(true);
});

test("every duplicate-tile case", () => {
  for (const row of fixture.cases as Case[]) {
    const { name, command, linkedMesh, ...expected } = row;
    expect(duplicate(command.id, linkedMesh), name).toEqual(expected);
  }
});

test("a copy is allowed exactly where the original is", () => {
  for (const row of (fixture.cases as Case[]).filter((row) => row.tile)) {
    const after = [...rules, ...row.rules!];
    const source = row.command.id;
    const copy = row.tile!.id;
    const verdicts = (tile: string) => after.filter((rule) => rule.tileAId === tile || rule.tileBId === tile).map((rule) => JSON.stringify({ ...rule, id: "", tileAId: rule.tileAId === copy ? source : rule.tileAId, tileBId: rule.tileBId === copy ? source : rule.tileBId }));
    expect(new Set(verdicts(copy)), row.name).toEqual(new Set(verdicts(source)));
  }
});
'''

def rs_test(a):
    k=ARTS[a]; n=k['n']
    imports={'wfc2d':("Wfc2dRule","Wfc2dTile","crate::examples::two_room_corridor::document()"),
             'grid3d':("Grid3dRule","Grid3dTile","crate::examples::blocks::snapshot()"),
             'wfc3d':("GraphRule","Tile","crate::examples::two_room_corridor::snapshot()")}[n]
    rule,tile,base=imports
    linked=""
    if k['linked']:
        handle={'grid3d':'semio_s_artifact_wfc_grid3d_snapshot::mesh_child_handle','wfc3d':'semio_s_artifact_wfc_3d_snapshot::mesh_child_handle'}[n]
        linked=f'''        if let Some(linked) = case["linkedMesh"].as_str() {{
            for tile in document.tiles.iter_mut().filter(|tile| tile.id == linked) {{
                tile.media = crate::schema::snapshot::{k['linked']}::MeshChild {{ child: {handle}(linked) }};
            }}
        }}
'''
    refusal='''Err(refusal) => {
                let expected = match refusal {
                    DuplicateRefusal::Unknown => "unknown",
''' + ('''                    DuplicateRefusal::LinkedMesh => "linked-mesh",
''' if k['linked'] else '') + '''                };
                assert_eq!(case["refused"].as_str(), Some(expected), "{name}");
                continue;
            }'''
    mutv=k['mut']
    return f'''//! 🧪️ Duplicate tile against the language-agnostic fixture `🧫️fixtures/👯️duplicate-tile.json`, which `🟦️.ts` checks with an independent model.

use super::*;

fn decode<T: semio_framework_value::FromValue>(value: &serde_json::Value) -> T {{
    semio_framework_pack_json::from_json_str(&value.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("the fixture row decodes")
}}

#[test]
fn every_duplicate_tile_case_adds_the_fixture_rows_and_undoes_exactly() {{
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/👯️duplicate-tile.json")).expect("fixture");
    for case in fixture["cases"].as_array().expect("cases") {{
        let name = case["name"].as_str().expect("name");
        let mut document = {base};
        document.tiles = decode::<Vec<{tile}>>(&fixture["document"]["tiles"]);
        document.rules = decode::<Vec<{rule}>>(&fixture["document"]["rules"]);
{linked}        let source = case["command"]["id"].as_str().expect("id");
        let rows = match duplicate_tile(&document, source) {{
            Ok(rows) => rows,
            {refusal}
        }};
        let mut tiles = Vec::new();
        let mut rules = Vec::new();
        for row in &rows {{
            match row {{
                {mutv}::CreateTile(row) => tiles.push(row.tile.clone()),
                {mutv}::CreateRule(row) => rules.push(row.rule.clone()),
                other => panic!("{{name}}: unexpected row {{other:?}}"),
            }}
        }}
        assert_eq!(tiles, [decode::<{tile}>(&case["tile"])], "{{name}}");
        assert_eq!(rules, decode::<Vec<{rule}>>(&case["rules"]), "{{name}}");
        let mut after = document.clone();
        let mut undo = Vec::new();
        for row in &rows {{
            undo.push(crate::mutations::inverse_{n}_mutation(&after, row).expect("inverse"));
            after = protocol::apply_mutation(&after, row).expect("applies").0;
        }}
        assert_eq!((after.tiles.len(), after.rules.len()), (document.tiles.len() + 1, document.rules.len() + rules.len()), "{{name}}");
        for steps in undo.iter().rev() {{
            for step in steps.iter().rev() {{
                after = protocol::apply_mutation(&after, step).expect("undoes").0;
            }}
        }}
        assert_eq!(after, document, "{{name}}: one undo restores the document");
    }}
}}
'''

RRS = """//! 🔀️ Re-roll seed: the next seed of a document, so one command gives a new result that every peer and every replay reproduces.

/// 🎲️ The seed after `seed`: the first output of SplitMix64 cut to the 53 bits every number form carries exactly.
pub fn next_seed(seed: u64) -> u64 {
    let mut mixed = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
    mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    (mixed ^ (mixed >> 31)) >> 11
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
"""
RSCHEMA={"$schema":"http://json-schema.org/draft-07/schema#","title":"reroll-seed","description":"The reroll-seed command takes no argument; its fixture names the seed that follows each seed.","type":"object","required":["cases"],"additionalProperties":False,"properties":{"cases":{"type":"array","minItems":1,"items":{"type":"object","required":["seed","next"],"additionalProperties":False,"properties":{"seed":{"type":"integer","minimum":0,"maximum":9007199254740991},"next":{"type":"integer","minimum":0,"maximum":9007199254740991}}}}}}
RRT = """//! 🧪️ Re-roll seed against the language-agnostic fixture `🧫️fixtures/🔀️reroll-seed.json`, which `🟦️.ts` checks with its own SplitMix64.

use super::*;

#[test]
fn every_seed_has_the_fixture_successor() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔀️reroll-seed.json")).expect("fixture");
    for case in fixture["cases"].as_array().expect("cases") {
        let seed = case["seed"].as_u64().expect("seed");
        assert_eq!(next_seed(seed), case["next"].as_u64().expect("next"), "{seed}");
    }
}
"""
RTS = """/** 🧪️ SplitMix64 in BigInt, checked against the published first output of seed 0 and `🧫️fixtures/🔀️reroll-seed.json`. */
import Ajv from "ajv";
import { expect, test } from "bun:test";
import schema from "../../🧬️schema/🔣️.json";
import fixture from "../🧫️fixtures/🔀️reroll-seed.json";

const splitmix = (seed: bigint): bigint => {
  const wrap = (value: bigint): bigint => BigInt.asUintN(64, value);
  let mixed = wrap(seed + 0x9e3779b97f4a7c15n);
  mixed = wrap((mixed ^ (mixed >> 30n)) * 0xbf58476d1ce4e5b9n);
  mixed = wrap((mixed ^ (mixed >> 27n)) * 0x94d049bb133111ebn);
  return mixed ^ (mixed >> 31n);
};

test("the generator matches the published SplitMix64 vector", () => {
  expect(splitmix(0n)).toBe(0xe220a8397b1dcdafn);
});

test("every seed has the fixture successor", () => {
  const validate = new Ajv({ allErrors: true, strict: false }).compile(schema);
  expect(validate(fixture), JSON.stringify(validate.errors)).toBe(true);
  for (const row of fixture.cases) expect(splitmix(BigInt(row.seed)) >> 11n, String(row.seed)).toBe(BigInt(row.next));
});
"""

def main():
    for a,k in ARTS.items():
        base=ROOT+'/'+a+S
        d=base+'/👯️duplicate-tile'
        put(d+'/🦀️.rs',rust_fixed(a))
        put(d+'/🧬️schema/🔣️.json',json.dumps(schema(a),indent=2,ensure_ascii=False)+'\n')
        put(d+'/🧪️tests/🧫️fixtures/👯️duplicate-tile.json',json.dumps(fixture(a),indent=1,ensure_ascii=False)+'\n')
        put(d+'/🧪️tests/🔬️unit/🟦️.ts',ts_test(a))
        put(d+'/🧪️tests/🔬️unit/🦀️.rs',rs_test(a))
        r=base+'/🔀️reroll-seed'
        put(r+'/🦀️.rs',RRS.replace('MUT',k['mut']))
        put(r+'/🧬️schema/🔣️.json',json.dumps(RSCHEMA,indent=2)+'\n')
        put(r+'/🧪️tests/🧫️fixtures/🔀️reroll-seed.json',json.dumps({"cases":[{"seed":s,"next":splitmix(s)} for s in [0,1,7,42,1000000,9007199254740991]]},indent=1)+'\n')
        put(r+'/🧪️tests/🔬️unit/🦀️.rs',RRT)
        put(r+'/🧪️tests/🔬️unit/🟦️.ts',RTS)
main()
