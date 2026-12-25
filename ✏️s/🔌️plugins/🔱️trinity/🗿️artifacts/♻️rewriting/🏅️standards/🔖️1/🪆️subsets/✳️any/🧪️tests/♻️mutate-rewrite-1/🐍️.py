"""🧪️ Second implementation of the Rewriting rule document and its mutations, written from the declared snapshot and mutation schemas."""
import copy
import json
import re
import struct
from pathlib import Path
from semio_repo_test import Adapter, Outcome

SCHEMA_ROOT = Path(__file__).resolve().parents[2] / "🧬️schema"
ARTIFACT = json.loads((SCHEMA_ROOT / "🔣️.json").read_text("utf-8"))
LEAVES = [json.loads(path.read_text("utf-8")) for path in SCHEMA_ROOT.glob("🧬️mutations/*/🧬️schema/🔣️.json")]
PAYLOADS = {leaf["properties"]["mutation"]["const"]: leaf for leaf in LEAVES}
KINDS = ("edit-working-graph", "create-rule-node", "change-rule-node", "delete-rule-node", "create-rule-edge", "change-rule-edge", "delete-rule-edge", "rename-rule-variable", "edit-condition", "set-assignment", "remove-assignment", "set-parameter-spec", "remove-parameter-spec", "change-strategy", "change-parameter-binding", "remove-parameter-binding", "change-rule-layout-point", "remove-rule-layout-point", "drag-rule-nodes", "set-rule-layout-points")
TAGS = {kind: kind.split("-")[0] + "".join(part.title() for part in kind.split("-")[1:]) for kind in KINDS}
MEMBERS = ("workingGraph", "rule", "parameterBindings", "ruleLayout")
KEYWORDS = {"OR", "AND", "NOT", "IN", "TRUE", "FALSE", "NULL"}
IDENTIFIER = re.compile(r"[A-Za-z_][A-Za-z0-9_]*")
TOKENS = re.compile(r""""(?:\\.|[^"\\])*"?|'[^']*'?|-?[0-9][0-9.]*|[A-Za-z_][A-Za-z0-9_]*|\S""")
KEYS = {"nodes": lambda item: item["var"], "edges": lambda item: item["var"], "assignments": lambda item: item["var"] + "." + item["property"], "parameters": lambda item: item["name"]}
TYPES = {"object": dict, "array": list, "string": str, "boolean": bool, "integer": int}

class Refusal(Exception):
    def __init__(self, code, status="rejected"):
        super().__init__(code)
        self.code, self.status = code, status

def require(condition, message):
    if not condition:
        raise AssertionError(message)

def no_op():
    raise Refusal("mutation.no-op", "no-op")

def word(value):
    require(isinstance(value, dict) and set(value) == {"bits"} and re.fullmatch("[0-9a-f]{16}", value["bits"]) is not None, "binary64 word required: %r" % (value,))
    return value

def decimal(value):
    return struct.unpack(">d", bytes.fromhex(word(value)["bits"]))[0]

def encode(number):
    return {"bits": struct.pack(">d", number).hex()}

def property_value(value):
    kind = value["kind"]
    payload = "values" if kind in ("array", "object") else "value"
    require(set(value) == ({"kind"} if kind == "null" else {"kind", payload}), "closed property value required: %r" % (value,))
    if kind == "number":
        word(value["value"])
    elif kind in ("bool", "string"):
        require(isinstance(value["value"], bool if kind == "bool" else str), "typed property value required")
    elif kind in ("array", "object"):
        for item in value["values"] if kind == "array" else value["values"].values():
            property_value(item)
    else:
        require(kind == "null", "unknown property kind %r" % kind)

def working_graph(graph):
    require({"schema", "name", "manifestId", "camera", "content", "query"} <= set(graph) <= {"schema", "name", "manifestId", "camera", "content", "rootNodeId", "query"}, "closed working graph required")
    require(set(graph["camera"]) == {"x", "y", "zoom"}, "closed camera required")
    for axis in graph["camera"].values():
        word(axis)
    require(graph["content"]["target"]["dialect"] == {"artifactKind": "s.stdio.semio", "standard": "v1", "subset": "graph"}, "working graph requires its Semio graph child")

def validate(value, schema):
    reference = schema.get("$ref")
    if reference is not None:
        if reference.endswith("property-value.json"):
            return property_value(value)
        if reference.endswith("Binary64Transport"):
            return word(value)
        if reference.endswith(("jack/snapshot.json", "#/properties/workingGraph")):
            return working_graph(value)
        node = ARTIFACT
        for part in reference.split("#/")[1].split("/"):
            node = node[part]
        return validate(value, node)
    require("const" not in schema or value == schema["const"], "constant %r required, found %r" % (schema.get("const"), value))
    require("enum" not in schema or value in schema["enum"], "%r is outside %r" % (value, schema.get("enum")))
    if "type" in schema:
        require(type(value) is TYPES[schema["type"]], "%s required, found %r" % (schema["type"], value))
    if isinstance(value, dict):
        require(set(schema.get("required", ())) <= set(value), "missing one of %r in %r" % (schema.get("required"), value))
        for key, item in value.items():
            inner = schema.get("properties", {}).get(key, schema.get("additionalProperties", True))
            require(inner is not False, "undeclared field %r" % key)
            if isinstance(inner, dict):
                validate(item, inner)
    elif isinstance(value, list) and "items" in schema:
        for item in value:
            validate(item, schema["items"])

def validate_child(child):
    require(set(child) == {"schema", "nodes", "edges"} and child["schema"] == "stdio.semio.graph", "full declared Semio child required")

def validate_owner(owner):
    parent, child = owner
    validate(parent, ARTIFACT)
    for name, key in KEYS.items():
        keys = [key(item) for item in parent["rule"][name]]
        require(keys == sorted(set(keys)), "rule %s must be unique and in key order: %r" % (name, keys))
    validate_child(child)

def find(items, name, key):
    return next((item for item in items[name] if KEYS[name](item) == key), None)

def put(items, name, item):
    items[name] = sorted([other for other in items[name] if KEYS[name](other) != KEYS[name](item)] + [copy.deepcopy(item)], key=KEYS[name])

def drop(items, name, keys):
    items[name] = [item for item in items[name] if KEYS[name](item) not in keys]

def declares(rule, var):
    return find(rule, "nodes", var) is not None or find(rule, "edges", var) is not None

def incident(rule, var):
    return [edge for edge in rule["edges"] if var in (edge["source"]["node"], edge["target"]["node"])]

def role_fits(edge, end):
    role = edge["role"]
    if role == "preserve":
        return end["role"] == "preserve"
    if role == "forbid":
        return end["role"] in ("preserve", "delete") or end["role"] == "forbid" and end.get("group") == edge.get("group")
    return end["role"] in ("preserve", role)

def has_port(node, end):
    return "port" not in end or any(port["id"] == end["port"] for port in node["ports"])

def check_variable(var):
    if IDENTIFIER.fullmatch(var) is None or var.upper() in KEYWORDS:
        raise Refusal("mutation.invariant")

def check_property(name):
    if IDENTIFIER.fullmatch(name) is None:
        raise Refusal("mutation.invariant")

def check_node(node):
    check_variable(node["var"])
    ids = [port["id"] for port in node["ports"]]
    if "" in ids or len(ids) != len(set(ids)):
        raise Refusal("mutation.invariant")

def check_edge(rule, edge):
    ends = [(find(rule, "nodes", edge[side]["node"]), edge[side]) for side in ("source", "target")]
    if any(node is None or not has_port(node, end) for node, end in ends):
        raise Refusal("mutation.target-missing")
    if not all(role_fits(edge, node) for node, _ in ends):
        raise Refusal("mutation.invariant")

def rename_references(text, source, target):
    tokens = list(TOKENS.finditer(text))
    pieces, copied = [], 0
    for index in range(len(tokens) - 1):
        if tokens[index].group() == source and tokens[index + 1].group() == "." and not (index and tokens[index - 1].group() == "$"):
            pieces += [text[copied:tokens[index].start()], target]
            copied = tokens[index].end()
    return "".join(pieces) + text[copied:]

def mentions(rule, var):
    texts = [rule.get("condition", "")] + [group.get("condition", "") for group in rule.get("groups", [])] + [assignment["expression"] for assignment in rule["assignments"]]
    return any(rename_references(text, var, "") != text for text in texts)

def position(parent, var):
    for index, node in enumerate(parent["rule"]["nodes"]):
        if node["var"] == var:
            point = parent["ruleLayout"].get(var)
            return (decimal(point["x"]), decimal(point["y"])) if point else (index % 4 * 220.0, index // 4 * 160.0)
    return None

def set_entry(table, key, value):
    if table.get(key) == value:
        no_op()
    table[key] = copy.deepcopy(value)

def remove_entry(table, key):
    if table.pop(key, None) is None:
        no_op()

def edit(parent, child, kind, mutation, replacement):
    rule, layout = parent["rule"], parent["ruleLayout"]
    if kind == "edit-working-graph":
        if parent["workingGraph"] == mutation["newWorkingGraph"]:
            no_op()
        require(replacement is not None, "edit-working-graph requires its declared replacement child")
        parent["workingGraph"] = copy.deepcopy(mutation["newWorkingGraph"])
        return copy.deepcopy(replacement)
    if kind == "create-rule-node":
        node = mutation["node"]
        check_node(node)
        if declares(rule, node["var"]):
            raise Refusal("mutation.duplicate-id")
        put(rule, "nodes", node)
    elif kind == "change-rule-node":
        node = mutation["node"]
        check_node(node)
        current = find(rule, "nodes", node["var"])
        if current is None:
            raise Refusal("mutation.target-missing")
        if current == node:
            no_op()
        for edge in incident(rule, node["var"]):
            for side, other in (("source", "target"), ("target", "source")):
                if edge[side]["node"] != node["var"]:
                    continue
                if not has_port(node, edge[side]):
                    raise Refusal("mutation.target-referenced")
                peer = node if edge[other]["node"] == node["var"] else find(rule, "nodes", edge[other]["node"])
                if not (role_fits(edge, node) and role_fits(edge, peer)):
                    raise Refusal("mutation.invariant")
        put(rule, "nodes", node)
    elif kind == "delete-rule-node":
        var = mutation["var"]
        if find(rule, "nodes", var) is None:
            no_op()
        edges = {edge["var"] for edge in incident(rule, var)}
        drop(rule, "nodes", {var})
        drop(rule, "edges", edges)
        rule["assignments"] = [item for item in rule["assignments"] if item["var"] not in edges | {var}]
        layout.pop(var, None)
    elif kind in ("create-rule-edge", "change-rule-edge"):
        edge = mutation["edge"]
        if kind == "create-rule-edge":
            check_variable(edge["var"])
            if declares(rule, edge["var"]):
                raise Refusal("mutation.duplicate-id")
        elif find(rule, "edges", edge["var"]) is None:
            raise Refusal("mutation.target-missing")
        elif find(rule, "edges", edge["var"]) == edge:
            no_op()
        check_edge(rule, edge)
        put(rule, "edges", edge)
    elif kind == "delete-rule-edge":
        var = mutation["var"]
        if find(rule, "edges", var) is None:
            no_op()
        drop(rule, "edges", {var})
        rule["assignments"] = [item for item in rule["assignments"] if item["var"] != var]
    elif kind == "rename-rule-variable":
        rename(parent, mutation["from"], mutation["to"])
    elif kind == "edit-condition":
        group = mutation.get("group")
        if condition_of(rule, group) == mutation.get("newCondition"):
            no_op()
        if group is None:
            rule.pop("condition", None)
            if "newCondition" in mutation:
                rule["condition"] = mutation["newCondition"]
        else:
            forbidden = {item.get("group", "") for item in rule["nodes"] + rule["edges"] if item["role"] == "forbid"}
            if "newCondition" in mutation and group not in forbidden:
                raise Refusal("mutation.target-missing")
            groups = [item for item in rule.get("groups", []) if item["name"] != group]
            if "newCondition" in mutation:
                groups.append({"name": group, "condition": mutation["newCondition"]})
            rule.pop("groups", None)
            if groups:
                rule["groups"] = sorted(groups, key=lambda item: item["name"])
    elif kind == "set-assignment":
        assignment = mutation["assignment"]
        check_property(assignment["property"])
        if not declares(rule, assignment["var"]):
            raise Refusal("mutation.target-missing")
        if find(rule, "assignments", KEYS["assignments"](assignment)) == assignment:
            no_op()
        put(rule, "assignments", assignment)
    elif kind in ("remove-assignment", "remove-parameter-spec"):
        name, key = ("assignments", mutation["var"] + "." + mutation["property"]) if kind == "remove-assignment" else ("parameters", mutation["name"])
        if find(rule, name, key) is None:
            no_op()
        drop(rule, name, {key})
    elif kind == "set-parameter-spec":
        parameter = mutation["parameter"]
        check_property(parameter["name"])
        if find(rule, "parameters", parameter["name"]) == parameter:
            no_op()
        put(rule, "parameters", parameter)
    elif kind == "change-strategy":
        strategy = mutation["newStrategy"]
        if min(strategy["limits"].values()) < 1:
            raise Refusal("mutation.invariant")
        if rule["strategy"] == strategy:
            no_op()
        rule["strategy"] = copy.deepcopy(strategy)
    elif kind == "change-parameter-binding":
        set_entry(parent["parameterBindings"], mutation["key"], mutation["newValue"])
    elif kind == "remove-parameter-binding":
        remove_entry(parent["parameterBindings"], mutation["key"])
    elif kind == "change-rule-layout-point":
        set_entry(layout, mutation["key"], mutation["newPoint"])
    elif kind == "remove-rule-layout-point":
        remove_entry(layout, mutation["key"])
    elif kind == "drag-rule-nodes":
        drag(parent, mutation["targets"], decimal(mutation["dx"]), decimal(mutation["dy"]))
    else:
        place(layout, mutation["points"], mutation["cleared"])
    return child

def condition_of(rule, group):
    if group is None:
        return rule.get("condition")
    return next((item.get("condition") for item in rule.get("groups", []) if item["name"] == group), None)

def rename(parent, source, target):
    rule, layout = parent["rule"], parent["ruleLayout"]
    check_variable(target)
    if not declares(rule, source):
        raise Refusal("mutation.target-missing")
    if source == target:
        no_op()
    if declares(rule, target):
        raise Refusal("mutation.duplicate-id")
    if mentions(rule, target) or target in layout:
        raise Refusal("mutation.target-referenced")
    renamed = lambda var: target if var == source else var
    for node in rule["nodes"]:
        node["var"] = renamed(node["var"])
    for edge in rule["edges"]:
        edge["var"] = renamed(edge["var"])
        for side in ("source", "target"):
            edge[side]["node"] = renamed(edge[side]["node"])
    for assignment in rule["assignments"]:
        assignment["var"] = renamed(assignment["var"])
        assignment["expression"] = rename_references(assignment["expression"], source, target)
    if "condition" in rule:
        rule["condition"] = rename_references(rule["condition"], source, target)
    for group in rule.get("groups", []):
        if "condition" in group:
            group["condition"] = rename_references(group["condition"], source, target)
    for name in ("nodes", "edges", "assignments"):
        rule[name].sort(key=KEYS[name])
    if source in layout:
        layout[target] = layout.pop(source)

def drag(parent, targets, dx, dy):
    if not targets or len(set(targets)) != len(targets) or not all(abs(axis) < float("inf") for axis in (dx, dy)):
        raise Refusal("mutation.invariant")
    placed = [(var, at) for var in targets if (at := position(parent, var)) is not None]
    if not placed:
        raise Refusal("mutation.target-missing")
    if (dx, dy) == (0.0, 0.0):
        no_op()
    for var, (x, y) in placed:
        parent["ruleLayout"][var] = {"x": encode(x + dx), "y": encode(y + dy)}

def place(layout, points, cleared):
    keys = [point["key"] for point in points] + cleared
    if "" in keys or len(set(keys)) != len(keys) or not all(abs(decimal(point[axis])) < float("inf") for point in points for axis in ("x", "y")):
        raise Refusal("mutation.invariant")
    before = dict(layout)
    for point in points:
        layout[point["key"]] = {"x": point["x"], "y": point["y"]}
    for key in cleared:
        layout.pop(key, None)
    if layout == before:
        no_op()

def kind_of(mutation):
    tag = mutation.get("mutation")
    kind = next((kind for kind, known in TAGS.items() if known == tag), None)
    require(kind is not None, "unknown mutation %r" % tag)
    validate(mutation, PAYLOADS[tag])
    return kind

def attempt(owner, mutation, replacement=None):
    kind = kind_of(mutation)
    parent, child = copy.deepcopy(owner)
    try:
        child = edit(parent, child, kind, mutation, replacement)
    except Refusal as refusal:
        return refusal.status, refusal.code, owner
    validate_owner((parent, child))
    return "applied", None, (parent, child)

def apply_mutation(owner, mutation, replacement=None):
    status, code, result = attempt(owner, mutation, replacement)
    require(status == "applied", "%s must apply, found %s %s" % (mutation["mutation"], status, code))
    return result

def step(kind, **fields):
    return {"mutation": TAGS[kind], **copy.deepcopy(fields)}, None

def placements(parent, keys):
    layout = parent["ruleLayout"]
    return step("set-rule-layout-points", points=[{"key": key, **layout[key]} for key in keys if key in layout], cleared=[key for key in keys if key not in layout])

def inverse_mutations(owner, mutation):
    parent, child = owner
    rule, kind = parent["rule"], kind_of(mutation)
    assignments = lambda variables: [step("set-assignment", assignment=item) for item in rule["assignments"] if item["var"] in variables]
    if kind == "edit-working-graph":
        return [({"mutation": TAGS[kind], "newWorkingGraph": copy.deepcopy(parent["workingGraph"])}, copy.deepcopy(child))]
    if kind == "create-rule-node":
        return [step("delete-rule-node", var=mutation["node"]["var"])]
    if kind == "change-rule-node":
        return [step(kind, node=find(rule, "nodes", mutation["node"]["var"]))]
    if kind == "delete-rule-node":
        var, edges = mutation["var"], incident(rule, mutation["var"])
        point = parent["ruleLayout"].get(var)
        return [step("create-rule-node", node=find(rule, "nodes", var))] + [step("create-rule-edge", edge=edge) for edge in edges] + assignments({var} | {edge["var"] for edge in edges}) + ([step("change-rule-layout-point", key=var, newPoint=point)] if point else [])
    if kind == "create-rule-edge":
        return [step("delete-rule-edge", var=mutation["edge"]["var"])]
    if kind == "change-rule-edge":
        return [step(kind, edge=find(rule, "edges", mutation["edge"]["var"]))]
    if kind == "delete-rule-edge":
        return [step("create-rule-edge", edge=find(rule, "edges", mutation["var"]))] + assignments({mutation["var"]})
    if kind == "rename-rule-variable":
        return [step(kind, **{"from": mutation["to"], "to": mutation["from"]})]
    if kind == "edit-condition":
        group, previous = mutation.get("group"), condition_of(rule, mutation.get("group"))
        return [step(kind, **({} if group is None else {"group": group}), **({} if previous is None else {"newCondition": previous}))]
    if kind in ("set-assignment", "remove-assignment"):
        target = mutation.get("assignment", mutation)
        old = find(rule, "assignments", target["var"] + "." + target["property"])
        return [step("set-assignment", assignment=old) if old else step("remove-assignment", var=target["var"], property=target["property"])]
    if kind in ("set-parameter-spec", "remove-parameter-spec"):
        name = mutation["parameter"]["name"] if kind == "set-parameter-spec" else mutation["name"]
        old = find(rule, "parameters", name)
        return [step("set-parameter-spec", parameter=old) if old else step("remove-parameter-spec", name=name)]
    if kind == "change-strategy":
        return [step(kind, newStrategy=rule["strategy"])]
    if kind == "drag-rule-nodes":
        return [placements(parent, [var for var in mutation["targets"] if position(parent, var) is not None])]
    if kind == "set-rule-layout-points":
        return [placements(parent, [point["key"] for point in mutation["points"]] + mutation["cleared"])]
    field, change, remove, argument = ("parameterBindings", "change-parameter-binding", "remove-parameter-binding", "newValue") if kind.endswith("parameter-binding") else ("ruleLayout", "change-rule-layout-point", "remove-rule-layout-point", "newPoint")
    key = mutation["key"]
    return [step(change, key=key, **{argument: parent[field][key]}) if key in parent[field] else step(remove, key=key)]

def undo(owner, mutation, applied):
    for back, retained in inverse_mutations(owner, mutation):
        applied = apply_mutation(applied, back, retained)
    return applied

def map_delta(before, after):
    entries = {key: {"precondition": "present", "operation": {"kind": "remove"}} for key in before if key not in after}
    entries.update({key: {"precondition": "any", "operation": {"kind": "set", "value": value}} for key, value in after.items() if before.get(key) != value})
    return {"entries": entries} if entries else None

def sparse_diff(before, after):
    old, new = before[0], after[0]
    graph = None
    if old["workingGraph"] != new["workingGraph"]:
        graph = {field: new["workingGraph"].get(field) if old["workingGraph"].get(field) != new["workingGraph"].get(field) else None for field in ("schema", "name", "manifestId", "camera", "content", "query")}
        if old["workingGraph"].get("rootNodeId") != new["workingGraph"].get("rootNodeId"):
            graph["rootNodeId"] = new["workingGraph"].get("rootNodeId")
    rule = {}
    for name, key in KEYS.items():
        delta = map_delta({key(item): item for item in old["rule"][name]}, {key(item): item for item in new["rule"][name]})
        if delta:
            rule[name] = delta
    groups = [{item["name"]: item for item in owner["rule"].get("groups", [])} for owner in (old, new)]
    if groups[0] != groups[1]:
        entries = {name: {"precondition": "any", "operation": {"kind": "set", "value": value}} for name, value in groups[1].items() if groups[0].get(name) != value}
        entries.update({name: {"precondition": "present", "operation": {"kind": "remove"}} for name in groups[0] if name not in groups[1]})
        rule["groups"] = {"entries": entries}
    if old["rule"].get("condition") != new["rule"].get("condition"):
        rule["condition"] = new["rule"].get("condition")
    if old["rule"]["strategy"] != new["rule"]["strategy"]:
        rule["strategy"] = new["rule"]["strategy"]
    return {"workingGraph": graph, "rule": rule or None, "parameterBindings": map_delta(old["parameterBindings"], new["parameterBindings"]), "ruleLayout": map_delta(old["ruleLayout"], new["ruleLayout"])}

def fixture(ctx, role):
    prefix = role + " shared://"
    hits = [step["text"][len(role) + 1:] for step in ctx.scenario["steps"] if step["text"].startswith(prefix)]
    require(len(hits) == 1, "scenario %s must declare exactly one %s input" % (ctx.scenario["id"], role))
    return json.loads(ctx.input_bytes(hits[0]).decode("utf-8"))

def owner_input(ctx, parent_role, child_role):
    owner = (fixture(ctx, parent_role), fixture(ctx, child_role))
    validate_owner(owner)
    return owner

def payload(ctx):
    rows = [step["docString"] for step in ctx.scenario["steps"] if "docString" in step]
    require(len(rows) == 1, "exactly one declared typed payload required")
    return json.loads(rows[0])

def projection(owner):
    return {"snapshot": owner[0], "child": owner[1]}

def written(kind):
    if kind == "edit-working-graph":
        return ["workingGraph"]
    if kind.endswith("parameter-binding"):
        return ["parameterBindings"]
    if kind.endswith(("layout-point", "layout-points")) or kind == "drag-rule-nodes":
        return ["ruleLayout"]
    return ["rule", "ruleLayout"] if kind in ("delete-rule-node", "rename-rule-variable") else ["rule"]

def touches(scenario, kind, before, after):
    moved = [field for field in MEMBERS if before[0][field] != after[0][field] or field == "workingGraph" and before[1] != after[1]]
    require(moved == written(kind), "%s writes exactly %s, found %r" % (scenario, written(kind), moved))

def outcome_of(value):
    return Outcome(value, raw=json.dumps(value, separators=(",", ":"), ensure_ascii=False).encode("utf-8"))

def forward(ctx, kind, before, mutation, replacement):
    require(kind_of(mutation) == kind, "payload discriminator differs from the declared kind")
    applied = apply_mutation(before, mutation, replacement)
    touches(ctx.scenario["id"], kind, before, applied)
    restored = undo(before, mutation, applied)
    require(projection(restored) == projection(before), "inverse-%s must restore the complete declared parent and child" % kind)
    return applied, restored

def mutate_handler(kind, inverse=False):
    def handler(ctx):
        before = owner_input(ctx, "the real derived rule", "the real derived child")
        replacement = fixture(ctx, "the replacement working child") if kind == "edit-working-graph" else None
        applied, restored = forward(ctx, kind, before, payload(ctx), replacement)
        return outcome_of({"mutated": projection(applied), "restored": projection(restored)} if inverse else projection(applied))
    return handler

def spec_vector_handler(kind):
    def handler(ctx):
        before = owner_input(ctx, "the committed before-rule", "the committed before-child")
        replacement = fixture(ctx, "the committed after-child") if kind == "edit-working-graph" else None
        applied, _ = forward(ctx, kind, before, fixture(ctx, "the committed mutation"), replacement)
        after = owner_input(ctx, "the committed after-rule", "the committed after-child")
        require(projection(applied) == projection(after), "spec-vector-%s differs from the committed after owner: %r" % (kind, sparse_diff(applied, after)))
        computed, declared = sparse_diff(before, applied), fixture(ctx, "the committed diff")
        require(computed == declared, "spec-vector-%s differs from the committed diff: %r" % (kind, computed))
        require(fixture(ctx, "the committed outcome") == {"status": "applied"}, "a specification vector is accepting")
        return outcome_of(projection(applied))
    return handler

def refusals_handler(ctx):
    table = fixture(ctx, "the committed refusals")
    before = (table["before"], fixture(ctx, "the committed child"))
    validate_owner(before)
    rows = []
    for case in table["cases"]:
        status, code, after = attempt(before, case["mutation"])
        require((status, code) == (case["status"], case["code"]) and after == before, "%s: found %s %s" % (case["name"], status, code))
        rows.append({"name": case["name"], "status": status, "code": code})
    return outcome_of({"refusals": rows})

def commuting_handler(ctx):
    table = fixture(ctx, "the committed commuting pairs")
    before = (table["before"], fixture(ctx, "the committed child"))
    validate_owner(before)
    rows = []
    for first, second in table["pairs"]:
        one = apply_mutation(apply_mutation(before, first), second)
        other = apply_mutation(apply_mutation(before, second), first)
        require(projection(one) == projection(other), "%s and %s must commute" % (first["mutation"], second["mutation"]))
        rows.append(projection(one))
    return outcome_of({"commuting": rows})

def identity_handler(ctx):
    ground = owner_input(ctx, "the two-node ground-floor rule this case used to rest on", "the two-node ground-floor child")
    tower = owner_input(ctx, "the real derived rule", "the real derived child")
    for view, expected in ((ground, (2, 1, 2)), (tower, (180, 179, 364))):
        parent, child = view
        facts = (len(child["nodes"]), len(child["edges"]), sum(len(node["ports"]) for node in child["nodes"]))
        require(facts == expected, "committed full Nakagin facts differ: %r != %r" % (facts, expected))
        require("condition" in parent["rule"], "the actual rule retains its declared condition")
        names = {item["name"] for item in parent["rule"]["parameters"]}
        require(set(parent["parameterBindings"]) <= names, "a binding must retain its declared parameter")
    require(ground[0]["workingGraph"]["rootNodeId"] == tower[0]["workingGraph"]["rootNodeId"], "both authored owners retain the same root piece")
    return outcome_of({"groundFloor": projection(ground), "capsuleTower": projection(tower)})

def adapter():
    built = Adapter("python")
    for kind in KINDS:
        built = built.oracle("mutate-" + kind, mutate_handler(kind))
        built = built.oracle("inverse-" + kind, mutate_handler(kind, True))
        built = built.oracle("spec-vector-" + kind, spec_vector_handler(kind))
    return built.oracle("refusals", refusals_handler).oracle("commuting", commuting_handler).oracle("identity-round-trip", identity_handler)
