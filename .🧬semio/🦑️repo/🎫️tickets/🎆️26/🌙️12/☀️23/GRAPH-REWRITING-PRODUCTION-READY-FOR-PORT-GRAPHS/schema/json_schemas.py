"""Writes the artifact and snapshot JSON schemas of the rule, the mutation payload schemas, descriptors and the union."""
import json, os, sys
sys.path.insert(0, os.path.dirname(__file__))
from leaves import M, camel
R = "✏️s/🔌️plugins/🔱️trinity/🗿️artifacts/♻️rewriting/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/"
BASE = "https://json.schemas.assets.semio-tech.com/s/trinity/rewriting/"
ART = BASE + "artifact.json"
PROPERTY = "https://json.schemas.assets.semio-tech.com/framework/graph/manifest/property-value.json"

def ui(en, de, den=None, dde=None, **more):
    u = {"label": {"en": en, "de": de}}
    if den:
        u["description"] = {"en": den, "de": dde}
    u.update(more)
    return u

def obj(properties, required, **more):
    return {"type": "object", "additionalProperties": False, "required": required, "properties": properties, **more}

def defs(annotated):
    def a(schema, *args, **kw):
        return {**schema, "x-semio-ui": ui(*args, **kw)} if annotated else schema
    string = {"type": "string"}
    identifier = {"type": "string", "pattern": "^[A-Za-z_][A-Za-z0-9_]*$"}
    var = a(identifier, "Variable", "Variable", "Name the element is referred to by.", "Name, unter dem das Element angesprochen wird.", widget="text")
    kind = a(string, "Kind", "Art", "Kind the element has; empty matches any.", "Art des Elements; leer passt auf jede.", widget="text")
    role = a({"$ref": "#/$defs/RuleRole"}, "Role", "Rolle", "Which sides of the rule draw the element.", "Welche Regelseiten das Element zeigen.")
    group = a(string, "Forbidden group", "Verbotsgruppe", "Forbidden elements of one group form one pattern.", "Verbotene Elemente einer Gruppe bilden ein Muster.", widget="text")
    ensure = a({"type": "boolean"}, "Reuse existing", "Vorhandenes nutzen", "Reuse an equal element instead of creating one.", "Ein gleiches Element nutzen statt eines zu erzeugen.", widget="toggle")
    value = {"$ref": PROPERTY}
    limit = {"type": "integer", "minimum": 1, "maximum": 4294967295}
    return {
        "RuleRole": {"enum": ["preserve", "delete", "create", "forbid"]},
        "RulePortDirection": {"enum": ["in", "out", "undirected"]},
        "RulePort": obj({"id": a({"type": "string", "minLength": 1}, "Port", "Anschluss", widget="text"), "kind": kind,
                         "direction": a({"$ref": "#/$defs/RulePortDirection"}, "Direction", "Richtung")}, ["id"]),
        "RuleNode": obj({"var": var, "kind": kind, "role": role, "group": group, "ensure": ensure,
                         "ports": a({"type": "array", "items": {"$ref": "#/$defs/RulePort"}}, "Ports", "Anschlüsse")}, ["var", "role", "ensure", "ports"]),
        "RuleEndpoint": obj({"node": a(identifier, "Node", "Knoten", widget="text"), "port": a(string, "Port", "Anschluss", widget="text")}, ["node"]),
        "RuleEdge": obj({"var": var, "kind": kind, "role": role, "group": group, "ensure": ensure,
                         "directed": a({"type": "boolean"}, "Directed", "Gerichtet", "Whether the edge only matches in its direction.", "Ob die Kante nur in ihrer Richtung passt.", widget="toggle"),
                         "source": a({"$ref": "#/$defs/RuleEndpoint"}, "Source", "Start"), "target": a({"$ref": "#/$defs/RuleEndpoint"}, "Target", "Ziel")},
                        ["var", "role", "ensure", "directed", "source", "target"]),
        "RuleAssignment": obj({"var": var, "property": a(identifier, "Property", "Eigenschaft", widget="text"),
                               "expression": a(string, "Expression", "Ausdruck", "Jack expression; $name reads a parameter.", "Jack-Ausdruck; $name liest einen Parameter.", widget="multiline")},
                              ["var", "property", "expression"]),
        "ParameterKind": {"enum": ["string", "number", "boolean"]},
        "ParameterSpec": obj({"name": a(identifier, "Name", "Name", widget="text"),
                              "kind": a({"$ref": "#/$defs/ParameterKind"}, "Type", "Typ"),
                              "default": a(value, "Default", "Vorgabe")}, ["name", "kind", "default"]),
        "RuleMode": {"enum": ["once", "all", "exhaustive"]},
        "RuleDangling": {"enum": ["delete", "refuse"]},
        "RuleLimits": obj({"steps": a(limit, "Steps", "Schritte", widget="stepper"), "elements": a(limit, "Elements", "Elemente", widget="stepper"),
                           "matches": a(limit, "Matches", "Treffer", widget="stepper")}, ["steps", "elements", "matches"]),
        "RuleStrategy": obj({"mode": a({"$ref": "#/$defs/RuleMode"}, "Mode", "Modus"), "dangling": a({"$ref": "#/$defs/RuleDangling"}, "Dangling edges", "Hängende Kanten"),
                             "injective": a({"type": "boolean"}, "Injective", "Injektiv", "Different variables match different elements.", "Verschiedene Variablen treffen verschiedene Elemente.", widget="toggle"),
                             "limits": a({"$ref": "#/$defs/RuleLimits"}, "Limits", "Grenzen")}, ["mode", "dangling", "injective", "limits"]),
        "Rule": obj({"nodes": {"type": "array", "items": {"$ref": "#/$defs/RuleNode"}}, "edges": {"type": "array", "items": {"$ref": "#/$defs/RuleEdge"}},
                     "condition": string, "assignments": {"type": "array", "items": {"$ref": "#/$defs/RuleAssignment"}},
                     "parameters": {"type": "array", "items": {"$ref": "#/$defs/ParameterSpec"}}, "strategy": {"$ref": "#/$defs/RuleStrategy"}},
                    ["nodes", "edges", "assignments", "parameters", "strategy"]),
        "LayoutPoint": obj({"x": {"$ref": "#/$defs/Binary64"}, "y": {"$ref": "#/$defs/Binary64"}}, ["x", "y"]),
        "Binary64": obj({"bits": {"type": "string", "pattern": "^[0-9a-f]{16}$"}}, ["bits"]),
    }

def dump(path, value):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w") as f:
        f.write(json.dumps(value, ensure_ascii=False, indent=2) + "\n")

def document(file, title, ident, annotated):
    state = lambda s: {**s, "x-semio-state": "artifact"}
    dump(R + file, {"$schema": "http://json-schema.org/draft-07/schema#", "$id": ident, "title": title, **obj({
        "workingGraph": {"$ref": "https://json.schemas.assets.semio-tech.com/s/trinity/jack/snapshot.json", "x-semio-state": "artifact", "x-semio-child-kind": "s.stdio.semio"},
        "rule": state({"$ref": "#/$defs/Rule"}),
        "parameterBindings": state({"type": "object", "additionalProperties": {"$ref": PROPERTY}}),
        "ruleLayout": state({"type": "object", "additionalProperties": {"$ref": "#/$defs/LayoutPoint"}}),
    }, ["workingGraph", "rule", "parameterBindings", "ruleLayout"]), "$defs": defs(annotated)})

PAYLOAD = {
    "node": ({"$ref": ART + "#/$defs/RuleNode"}, "Node", "Knoten", "The rule node record.", "Der Datensatz des Regelknotens."),
    "edge": ({"$ref": ART + "#/$defs/RuleEdge"}, "Edge", "Kante", "The rule edge record.", "Der Datensatz der Regelkante."),
    "var": ({"type": "string", "minLength": 1}, "Variable", "Variable", "Variable of the element.", "Variable des Elements."),
    "from": ({"type": "string", "minLength": 1}, "Variable", "Variable", "Variable to rename.", "Umzubenennende Variable."),
    "to": ({"type": "string", "minLength": 1}, "New name", "Neuer Name", "Name the variable gets.", "Name, den die Variable erhält."),
    "new_condition": ({"type": "string"}, "Condition", "Bedingung", "Jack condition a match must satisfy; absent clears it.", "Jack-Bedingung, die ein Treffer erfüllen muss; fehlt sie, wird sie gelöscht."),
    "assignment": ({"$ref": ART + "#/$defs/RuleAssignment"}, "Assignment", "Zuweisung", "The property assignment.", "Die Eigenschaftszuweisung."),
    "property": ({"type": "string", "minLength": 1}, "Property", "Eigenschaft", "Assigned property.", "Zugewiesene Eigenschaft."),
    "parameter": ({"$ref": ART + "#/$defs/ParameterSpec"}, "Parameter", "Parameter", "The declared parameter.", "Der deklarierte Parameter."),
    "name": ({"type": "string", "minLength": 1}, "Parameter", "Parameter", "Name of the parameter.", "Name des Parameters."),
    "new_strategy": ({"$ref": ART + "#/$defs/RuleStrategy"}, "Strategy", "Strategie", "How the rule is applied.", "Wie die Regel angewendet wird."),
}
OPTIONAL = {"new_condition"}
INVERSE_ROWS = {"delete-rule-node": 4096, "delete-rule-edge": 256}
TAGS = ["edit-working-graph"] + [m["kind"] for m in M] + ["change-parameter-binding", "remove-parameter-binding", "change-rule-layout-point", "remove-rule-layout-point", "drag-rule-nodes", "set-rule-layout-points"]

def lower(name):
    head, *tail = name.split("_")
    return head + "".join(p.capitalize() for p in tail)

def leaf(m):
    d = R + "🧬️mutations/" + m["dir"] + "/"
    name = m["name"]
    properties = {"mutation": {"const": name[0].lower() + name[1:]}}
    required = ["mutation"]
    for order, (field, _, _) in enumerate(m["fields"]):
        schema, en, de, den, dde = PAYLOAD[field]
        properties[lower(field)] = {**schema, "x-semio-ui": ui(en, de, den, dde, role="value", group="value", order=10 * (order + 1))}
        if field not in OPTIONAL:
            required.append(lower(field))
    rows = {"x-semio-inverse-rows": {"bounded": INVERSE_ROWS[m["kind"]]}} if m["kind"] in INVERSE_ROWS else {}
    dump(d + "🧬️schema/🔣️.json", {"$schema": "http://json-schema.org/draft-07/schema#", "$id": BASE + f"mutation/{m['kind']}/schema.json", "title": name, **rows, **obj(properties, required)})
    words = " ".join(p.capitalize() for p in m["kind"].split("-"))
    dump(d + "🔣️.json", {"schemaVersion": 1, "owner": (R + "🧬️mutations/" + m["dir"]), "semanticKind": m["kind"], "displayName": words, "emoji": m["emoji"], "aggregateVariant": name,
        "payloadSchema": "🧬️schema/🔣️.json", "textOpcode": m["kind"], "binaryTag": TAGS.index(m["kind"]), "invertibility": "explicit-mutation", "diffParticipation": "detect",
        "outcomeClasses": ["applied", "no-op", "rejected"], "composition": "atomic",
        "requiredLanguageSurfaces": ["rust", "typescript", "graphql", "protobuf", "json-schema", "text", "binary"]})

if __name__ == "__main__":
    document("🔣️.json", "RewritingArtifact", ART, True)
    document("📸️snapshot/🔣️.json", "Rewriting Snapshot", BASE + "snapshot.json", False)
    for m in M:
        leaf(m)
    for directory, kind in [("🔧️change-parameter-binding", "change-parameter-binding"), ("🧹️remove-parameter-binding", "remove-parameter-binding"), ("📐️change-rule-layout-point", "change-rule-layout-point"),
                            ("🗑️remove-rule-layout-point", "remove-rule-layout-point"), ("🫳️drag-rule-nodes", "drag-rule-nodes"), ("📍️set-rule-layout-points", "set-rule-layout-points"), ("🖼️edit-working-graph", "edit-working-graph")]:
        path = R + "🧬️mutations/" + directory + "/🔣️.json"
        text = open(path).read()
        import re
        open(path, "w").write(re.sub(r'"binaryTag": \d+', f'"binaryTag": {TAGS.index(kind)}', text))
    order = TAGS
    dump(R + "🧬️mutations/🔣️.json", {"$schema": "http://json-schema.org/draft-07/schema#", "$id": BASE + "mutations.json", "title": "RewriteRuleMutation",
        "oneOf": [{"$ref": BASE + f"mutation/{kind}/schema.json"} for kind in order]})
    path = "✏️s/🔌️plugins/🔱️trinity/🗿️artifacts/♻️rewriting/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/💾️binary/🧬️mutations/📡️.protocol.semio"
    text = open(path).read()
    head = text[:text.index("record edit-working-graph")]
    open(path, "w").write(head + "".join(f"record {kind} tag={tag}\nfield payload bytes\n" for tag, kind in enumerate(TAGS)))
