"""Writes the Rust owners of the rule mutation leaves (component, diff, inverse, text and binary identity)."""
import os
R = "✏️s/🔌️plugins/🔱️trinity/🗿️artifacts/♻️rewriting/🏅️standards/🔖️1/🪆️subsets/✳️any/"
S = "crate::standards::v1::subsets::any::schema"
RULE = S + "::rule::"
DERIVE = ("#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, "
          "semio_framework_dsl_record_derive::DslReceiving, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]")

def write(path, text):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    open(path, "w").write(text)

def leaf(m):
    kind, name, mod = m["kind"], m["name"], m["kind"].replace("-", "_")
    d = R + "🧬️schema/🧬️mutations/" + m["dir"] + "/"
    fields = "".join(f"    {a}pub {f}: {t},\n" for f, t, a in m["fields"])
    args = ", ".join(f"{f}: {t}" for f, t, _ in m["fields"])
    names = ", ".join(f for f, _, _ in m["fields"])
    others = [o for o in m["inverse_kinds"] if o != kind]
    bounds = "".join(f" + From<{S}::mutations::{o.replace('-', '_')}::{camel(o)}>" for o in others)
    write(d + "🦀️.rs", f'''//! {m["emoji"]} Rewriting mutation `{kind}`: {m["doc"]}
use {S}::diff::RewritingDiff;
use {S}::snapshot::RewritingSnapshot;

//#region 🔖️Mutation
/// {m["emoji"]} `{kind}` payload.
{DERIVE}
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
#[dsl(keyword = "{kind}")]
pub struct {name} {{
{fields}}}

/// 🏗️ Builder of `{kind}` for any aggregate that wraps it.
pub fn {mod}<Op>({args}) -> Op
where
    Op: From<{name}>,
{{
    Op::from({name} {{ {names} }})
}}

impl<Op> protocol::MutationKind<RewritingSnapshot, Op> for {name}
where
    Op: protocol::Mutation<RewritingSnapshot, Diff = RewritingDiff> + From<{name}>{bounds},
{{
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor {{ verb: "{m["verb"]}", entity: "{m["entity"]}", kind: "{kind}", record: "{m["record"]}" }};

    fn label(&self) -> semio_ui_locale::LocalizedLabel {{
        {m["label"]}
    }}
    fn target(&self) -> Vec<String> {{
        {m["target"]}
    }}
}}

impl<Op> protocol::ColdMutationKind<RewritingSnapshot, Op> for {name}
where
    Op: protocol::ColdMutation<RewritingSnapshot, ReferenceDiff = RewritingDiff> + From<{name}>{bounds},
{{
    fn diff(&self, base: &RewritingSnapshot) -> protocol::MutationOutcome<RewritingDiff> {{
        super::diff::diff(self, base)
    }}
    fn inverse(&self, base: &RewritingSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {{
        super::inverse::inverse(self, base)
    }}
}}
//#endregion 🔖️Mutation
''')
    write(d + "🔺️diff/🦀️.rs", f'''//! 🔺️ Sparse diff of `{kind}`.
use {S}::diff::{{RewritingDiff{", RulePatch" if "RulePatch" in m["diff"] else ""}}};
use {S}::snapshot::RewritingSnapshot;
{m["diff_uses"]}
//#region 🔖️Diff
pub fn diff(payload: &super::{name}, base: &RewritingSnapshot) -> protocol::MutationOutcome<RewritingDiff> {{
{m["diff"]}}}
//#endregion 🔖️Diff
''')
    inv_bounds = " + ".join(f"From<{S}::mutations::{o.replace('-', '_')}::{camel(o)}>" for o in m["inverse_kinds"])
    inv_uses = "".join(f"use {S}::mutations::{o.replace('-', '_')}::{o.replace('-', '_')};\n" for o in m["inverse_kinds"])
    write(d + "↩️inverse/🦀️.rs", f'''//! ↩️ Inverse of `{kind}`: concrete mutations built from the base, listed so that replay in reverse order restores it.
{inv_uses}use {S}::snapshot::RewritingSnapshot;
{m.get("inverse_uses", "")}
//#region 🔖️Inverse
pub fn inverse<Op>(payload: &super::{name}, base: &RewritingSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: {inv_bounds},
{{
    if protocol::DiffAlgebra::<RewritingSnapshot>::is_empty(super::diff::diff(payload, base).diff()) {{
        return Ok(Vec::new());
    }}
{m["inverse"]}}}
//#endregion 🔖️Inverse
''')
    write(R + f"🚪️io/📝️text/🧬️mutations/{m['dir']}/🦀️.rs", f'//! 📝️ Direct text-codec identity of {kind} / {name}.\n\npub const TEXT_OPCODE: &str = "{kind}";\n')
    write(R + f"🚪️io/💾️binary/🧬️mutations/{m['dir']}/🦀️.rs", f'//! 💾️ Direct binary-codec identity of {kind} / {name}.\n\npub const BINARY_TAG: u8 = dsl::protocol_record::tag_u8(include_str!("../📡️.protocol.semio"), "{kind}");\n')

def camel(kind):
    return "".join(p.capitalize() for p in kind.split("-"))

def label(en, de, *args):
    a = ", ".join(args)
    if a:
        return f'semio_ui_locale::LocalizedLabel::native(&format!("{en}", {a}), &format!("{de}", {a}))'
    return f'semio_ui_locale::LocalizedLabel::native("{en}", "{de}")'

SUPPORT = f"use {S}::mutations::support;\n"
PATCH = "protocol::MutationOutcome::new(RewritingDiff { rule: Some(RulePatch { %s, ..Default::default() }), ..Default::default() })"
def noop(msg):
    return f'return protocol::MutationOutcome::empty().warning("mutation.no-op", {msg});'
def refuse(code, msg, target, level="error"):
    return f'return protocol::MutationOutcome::{level}("{code}", {msg}, [{target}.clone()]);'

M = []
def add(**m):
    M.append(m)

add(dir="🟢️create-rule-node", emoji="🟢️", kind="create-rule-node", name="CreateRuleNode", verb="create", entity="rule-node", record="CreatedRuleNode",
    doc="adds one node to the rule graph.", fields=[("node", RULE + "RuleNode", "")],
    label=label('Add rule node \\"{}\\"', 'Regelknoten \\"{}\\" hinzufügen', "self.node.var"), target="vec![self.node.var.clone()]",
    diff_uses=SUPPORT + "use replication::MapDelta;\n", inverse_kinds=["delete-rule-node"],
    diff=f'''    let node = &payload.node;
    if let Some(fault) = support::node_fault(node) {{
        {refuse("mutation.invariant", "fault", "node.var", "fatal")}
    }}
    if base.rule.declares(&node.var) {{
        {refuse("mutation.duplicate-id", 'format!("The rule already declares the variable \\"{}\\".", node.var)', "node.var")}
    }}
    {PATCH % "nodes: Some(MapDelta::set(node.var.clone(), node.clone()))"}
''', inverse="    Ok(vec![delete_rule_node(payload.node.var.clone())])\n")

add(dir="🔵️change-rule-node", emoji="🔵️", kind="change-rule-node", name="ChangeRuleNode", verb="change", entity="rule-node", record="ChangedRuleNode",
    doc="replaces the node with the same variable: kind, role, group, ensure and ports.", fields=[("node", RULE + "RuleNode", "")],
    label=label('Change rule node \\"{}\\"', 'Regelknoten \\"{}\\" ändern', "self.node.var"), target="vec![self.node.var.clone()]",
    diff_uses=SUPPORT + "use replication::MapDelta;\n", inverse_kinds=["change-rule-node"],
    diff=f'''    let node = &payload.node;
    if let Some(fault) = support::node_fault(node) {{
        {refuse("mutation.invariant", "fault", "node.var", "fatal")}
    }}
    let Some(current) = base.rule.node(&node.var) else {{
        {refuse("mutation.target-missing", 'format!("The rule has no node \\"{}\\".", node.var)', "node.var")}
    }};
    if current == node {{
        {noop('format!("Rule node \\"{}\\" is already up to date.", node.var)')}
    }}
    if let Some((code, fault)) = support::incidence_fault(&base.rule, node) {{
        return protocol::MutationOutcome::error(code, fault, [node.var.clone()]);
    }}
    {PATCH % "nodes: Some(MapDelta::set(node.var.clone(), node.clone()))"}
''', inverse="    Ok(base.rule.node(&payload.node.var).map(|node| change_rule_node(node.clone())).into_iter().collect())\n")

add(dir="🔴️delete-rule-node", emoji="🔴️", kind="delete-rule-node", name="DeleteRuleNode", verb="delete", entity="rule-node", record="DeletedRuleNode",
    doc="removes a node with its edges, the assignments of all of them and its layout position.", fields=[("var", "String", "")],
    label=label('Delete rule node \\"{}\\"', 'Regelknoten \\"{}\\" löschen', "self.var"), target="vec![self.var.clone()]",
    diff_uses=SUPPORT + "use replication::MapDelta;\n",
    inverse_kinds=["create-rule-node", "create-rule-edge", "set-assignment", "change-rule-layout-point"],
    diff=f'''    let var = &payload.var;
    if base.rule.node(var).is_none() {{
        {noop('format!("Rule node \\"{var}\\" is already absent.")')}
    }}
    let edges = support::incident_edges(&base.rule, var);
    let removed: Vec<&str> = std::iter::once(var.as_str()).chain(edges.iter().map(|edge| edge.var.as_str())).collect();
    let mut edge_delta = MapDelta::default();
    for edge in &edges {{
        edge_delta.absorb(MapDelta::remove(edge.var.clone()));
    }}
    let patch = RulePatch {{
        nodes: Some(MapDelta::remove(var.clone())),
        edges: (!edges.is_empty()).then_some(edge_delta),
        assignments: support::remove_assignments(&base.rule, &removed),
        ..Default::default()
    }};
    let layout = base.rule_layout.contains_key(var).then(|| MapDelta::remove(var.clone()));
    let outcome = protocol::MutationOutcome::new(RewritingDiff {{ rule: Some(patch), rule_layout: layout, ..Default::default() }});
    match edges.is_empty() {{
        true => outcome,
        false => outcome.absorb_messages([protocol::MutationMessage::info("mutation.cascade", format!("{{}} edge(s) of \\"{{var}}\\" were removed with it.", edges.len())).at([var.clone()])]),
    }}
''', inverse='''    let Some(node) = base.rule.node(&payload.var) else {
        return Ok(Vec::new());
    };
    let edges = support::incident_edges(&base.rule, &payload.var);
    let owns = |var: &str| var == payload.var || edges.iter().any(|edge| edge.var == var);
    let mut undo: Vec<Op> = base.rule_layout.get(&payload.var).map(|point| change_rule_layout_point(payload.var.clone(), *point)).into_iter().collect();
    undo.extend(base.rule.assignments.iter().filter(|assignment| owns(&assignment.var)).map(|assignment| set_assignment(assignment.clone())));
    undo.extend(edges.iter().map(|edge| create_rule_edge((*edge).clone())));
    undo.push(create_rule_node(node.clone()));
    Ok(undo)
''', inverse_uses=SUPPORT)

add(dir="🔗️create-rule-edge", emoji="🔗️", kind="create-rule-edge", name="CreateRuleEdge", verb="create", entity="rule-edge", record="CreatedRuleEdge",
    doc="adds one edge between two nodes of the rule graph.", fields=[("edge", RULE + "RuleEdge", "")],
    label=label('Add rule edge \\"{}\\"', 'Regelkante \\"{}\\" hinzufügen', "self.edge.var"), target="vec![self.edge.var.clone()]",
    diff_uses=SUPPORT + "use replication::MapDelta;\n", inverse_kinds=["delete-rule-edge"],
    diff=f'''    let edge = &payload.edge;
    if let Some(fault) = support::variable_fault(&edge.var) {{
        {refuse("mutation.invariant", "fault", "edge.var", "fatal")}
    }}
    if base.rule.declares(&edge.var) {{
        {refuse("mutation.duplicate-id", 'format!("The rule already declares the variable \\"{}\\".", edge.var)', "edge.var")}
    }}
    if let Some((code, fault)) = support::edge_fault(&base.rule, edge) {{
        return protocol::MutationOutcome::error(code, fault, [edge.var.clone()]);
    }}
    {PATCH % "edges: Some(MapDelta::set(edge.var.clone(), edge.clone()))"}
''', inverse="    Ok(vec![delete_rule_edge(payload.edge.var.clone())])\n")

add(dir="🪢️change-rule-edge", emoji="🪢️", kind="change-rule-edge", name="ChangeRuleEdge", verb="change", entity="rule-edge", record="ChangedRuleEdge",
    doc="replaces the edge with the same variable.", fields=[("edge", RULE + "RuleEdge", "")],
    label=label('Change rule edge \\"{}\\"', 'Regelkante \\"{}\\" ändern', "self.edge.var"), target="vec![self.edge.var.clone()]",
    diff_uses=SUPPORT + "use replication::MapDelta;\n", inverse_kinds=["change-rule-edge"],
    diff=f'''    let edge = &payload.edge;
    let Some(current) = base.rule.edge(&edge.var) else {{
        {refuse("mutation.target-missing", 'format!("The rule has no edge \\"{}\\".", edge.var)', "edge.var")}
    }};
    if current == edge {{
        {noop('format!("Rule edge \\"{}\\" is already up to date.", edge.var)')}
    }}
    if let Some((code, fault)) = support::edge_fault(&base.rule, edge) {{
        return protocol::MutationOutcome::error(code, fault, [edge.var.clone()]);
    }}
    {PATCH % "edges: Some(MapDelta::set(edge.var.clone(), edge.clone()))"}
''', inverse="    Ok(base.rule.edge(&payload.edge.var).map(|edge| change_rule_edge(edge.clone())).into_iter().collect())\n")

add(dir="✂️delete-rule-edge", emoji="✂️", kind="delete-rule-edge", name="DeleteRuleEdge", verb="delete", entity="rule-edge", record="DeletedRuleEdge",
    doc="removes an edge and its assignments.", fields=[("var", "String", "")],
    label=label('Delete rule edge \\"{}\\"', 'Regelkante \\"{}\\" löschen', "self.var"), target="vec![self.var.clone()]",
    diff_uses=SUPPORT + "use replication::MapDelta;\n", inverse_kinds=["create-rule-edge", "set-assignment"],
    diff=f'''    let var = &payload.var;
    if base.rule.edge(var).is_none() {{
        {noop('format!("Rule edge \\"{var}\\" is already absent.")')}
    }}
    let patch = RulePatch {{ edges: Some(MapDelta::remove(var.clone())), assignments: support::remove_assignments(&base.rule, &[var.as_str()]), ..Default::default() }};
    protocol::MutationOutcome::new(RewritingDiff {{ rule: Some(patch), ..Default::default() }})
''', inverse='''    let Some(edge) = base.rule.edge(&payload.var) else {
        return Ok(Vec::new());
    };
    let mut undo: Vec<Op> = base.rule.assignments.iter().filter(|assignment| assignment.var == payload.var).map(|assignment| set_assignment(assignment.clone())).collect();
    undo.push(create_rule_edge(edge.clone()));
    Ok(undo)
''')

add(dir="🏷️rename-rule-variable", emoji="🏷️", kind="rename-rule-variable", name="RenameRuleVariable", verb="rename", entity="rule-variable", record="RenamedRuleVariable",
    doc="renames a node or edge variable in the graph, the condition, the assignments and the layout at once.", fields=[("from", "String", ""), ("to", "String", "")],
    label=label('Rename rule variable \\"{}\\" to \\"{}\\"', 'Regelvariable \\"{}\\" in \\"{}\\" umbenennen', "self.from", "self.to"), target="vec![self.from.clone()]",
    diff_uses=SUPPORT, inverse_kinds=["rename-rule-variable"],
    diff=f'''    let (from, to) = (&payload.from, &payload.to);
    if let Some(fault) = support::variable_fault(to) {{
        {refuse("mutation.invariant", "fault", "to", "fatal")}
    }}
    if !base.rule.declares(from) {{
        {refuse("mutation.target-missing", 'format!("The rule declares no variable \\"{from}\\".")', "from")}
    }}
    if from == to {{
        {noop('format!("The variable is already named \\"{to}\\".")')}
    }}
    if base.rule.declares(to) {{
        {refuse("mutation.duplicate-id", 'format!("The rule already declares the variable \\"{to}\\".")', "to")}
    }}
    if support::mentions(&base.rule, to) || base.rule_layout.contains_key(to) {{
        {refuse("mutation.target-referenced", 'format!("The rule already refers to \\"{to}\\" in an expression or its layout.")', "to")}
    }}
    let (patch, layout) = support::renamed(base, from, to);
    protocol::MutationOutcome::new(RewritingDiff {{ rule: Some(patch), rule_layout: layout, ..Default::default() }})
''', inverse="    Ok(vec![rename_rule_variable(payload.to.clone(), payload.from.clone())])\n")

add(dir="❓️edit-condition", emoji="❓️", kind="edit-condition", name="EditCondition", verb="edit", entity="condition", record="EditedCondition",
    doc="writes or clears the condition that filters matches.", fields=[("new_condition", "Option<String>", '#[value(default, skip_serializing_if = "Option::is_none")]\n    ')],
    label=label("Edit rule condition", "Regelbedingung bearbeiten"), target='vec!["condition".to_string()]',
    diff_uses="", inverse_kinds=["edit-condition"],
    diff=f'''    if base.rule.condition == payload.new_condition {{
        {noop('"The condition is already up to date."')}
    }}
    {PATCH % "condition: Some(payload.new_condition.clone())"}
''', inverse="    Ok(vec![edit_condition(base.rule.condition.clone())])\n")

add(dir="📝️set-assignment", emoji="📝️", kind="set-assignment", name="SetAssignment", verb="set", entity="assignment", record="SetAssignment",
    doc="writes the expression assigned to one property of one element.", fields=[("assignment", RULE + "RuleAssignment", "")],
    label=label("Set assignment {}.{}", "Zuweisung {}.{} setzen", "self.assignment.var", "self.assignment.property"), target="vec![self.assignment.var.clone(), self.assignment.property.clone()]",
    diff_uses=SUPPORT + f"use {RULE}{{assignment_key, keyed}};\nuse replication::MapDelta;\n", inverse_kinds=["set-assignment", "remove-assignment"],
    diff=f'''    let assignment = &payload.assignment;
    if let Some(fault) = support::property_fault(&assignment.property) {{
        {refuse("mutation.invariant", "fault", "assignment.property", "fatal")}
    }}
    if !base.rule.declares(&assignment.var) {{
        {refuse("mutation.target-missing", 'format!("The rule declares no variable \\"{}\\".", assignment.var)', "assignment.var")}
    }}
    let key = assignment_key(&assignment.var, &assignment.property);
    if keyed(&base.rule.assignments, &key) == Some(assignment) {{
        {noop('format!("Assignment \\"{key}\\" is already up to date.")')}
    }}
    {PATCH % "assignments: Some(MapDelta::set(key, assignment.clone()))"}
''', inverse='''    let assignment = &payload.assignment;
    Ok(vec![match keyed(&base.rule.assignments, &assignment_key(&assignment.var, &assignment.property)) {
        Some(old) => set_assignment(old.clone()),
        None => remove_assignment(assignment.var.clone(), assignment.property.clone()),
    }])
''', inverse_uses=f"use {RULE}{{assignment_key, keyed}};\n")

add(dir="🧽️remove-assignment", emoji="🧽️", kind="remove-assignment", name="RemoveAssignment", verb="remove", entity="assignment", record="RemovedAssignment",
    doc="removes the assignment of one property of one element.", fields=[("var", "String", ""), ("property", "String", "")],
    label=label("Remove assignment {}.{}", "Zuweisung {}.{} entfernen", "self.var", "self.property"), target="vec![self.var.clone(), self.property.clone()]",
    diff_uses=f"use {RULE}{{assignment_key, keyed}};\nuse replication::MapDelta;\n", inverse_kinds=["set-assignment"],
    diff=f'''    let key = assignment_key(&payload.var, &payload.property);
    if keyed(&base.rule.assignments, &key).is_none() {{
        {noop('format!("Assignment \\"{key}\\" is already absent.")')}
    }}
    {PATCH % "assignments: Some(MapDelta::remove(key))"}
''', inverse="    Ok(keyed(&base.rule.assignments, &assignment_key(&payload.var, &payload.property)).map(|old| set_assignment(old.clone())).into_iter().collect())\n",
    inverse_uses=f"use {RULE}{{assignment_key, keyed}};\n")

add(dir="🎛️set-parameter-spec", emoji="🎛️", kind="set-parameter-spec", name="SetParameterSpec", verb="set", entity="parameter-spec", record="SetParameterSpec",
    doc="declares a parameter or changes its type and default.", fields=[("parameter", RULE + "ParameterSpec", "")],
    label=label('Set rule parameter \\"{}\\"', 'Regelparameter \\"{}\\" setzen', "self.parameter.name"), target="vec![self.parameter.name.clone()]",
    diff_uses=SUPPORT + f"use {RULE}keyed;\nuse replication::MapDelta;\n", inverse_kinds=["set-parameter-spec", "remove-parameter-spec"],
    diff=f'''    let parameter = &payload.parameter;
    if let Some(fault) = support::property_fault(&parameter.name) {{
        {refuse("mutation.invariant", "fault", "parameter.name", "fatal")}
    }}
    if keyed(&base.rule.parameters, &parameter.name) == Some(parameter) {{
        {noop('format!("Parameter \\"{}\\" is already up to date.", parameter.name)')}
    }}
    {PATCH % "parameters: Some(MapDelta::set(parameter.name.clone(), parameter.clone()))"}
''', inverse='''    Ok(vec![match keyed(&base.rule.parameters, &payload.parameter.name) {
        Some(old) => set_parameter_spec(old.clone()),
        None => remove_parameter_spec(payload.parameter.name.clone()),
    }])
''', inverse_uses=f"use {RULE}keyed;\n")

add(dir="🗜️remove-parameter-spec", emoji="🗜️", kind="remove-parameter-spec", name="RemoveParameterSpec", verb="remove", entity="parameter-spec", record="RemovedParameterSpec",
    doc="removes a declared parameter.", fields=[("name", "String", "")],
    label=label('Remove rule parameter \\"{}\\"', 'Regelparameter \\"{}\\" entfernen', "self.name"), target="vec![self.name.clone()]",
    diff_uses=f"use {RULE}keyed;\nuse replication::MapDelta;\n", inverse_kinds=["set-parameter-spec"],
    diff=f'''    let name = &payload.name;
    if keyed(&base.rule.parameters, name).is_none() {{
        {noop('format!("Parameter \\"{name}\\" is already absent.")')}
    }}
    {PATCH % "parameters: Some(MapDelta::remove(name.clone()))"}
''', inverse="    Ok(keyed(&base.rule.parameters, &payload.name).map(|old| set_parameter_spec(old.clone())).into_iter().collect())\n",
    inverse_uses=f"use {RULE}keyed;\n")

add(dir="♟️change-strategy", emoji="♟️", kind="change-strategy", name="ChangeStrategy", verb="change", entity="strategy", record="ChangedStrategy",
    doc="replaces the application strategy.", fields=[("new_strategy", RULE + "RuleStrategy", "")],
    label=label("Change rule strategy", "Anwendungsstrategie ändern"), target='vec!["strategy".to_string()]',
    diff_uses="", inverse_kinds=["change-strategy"],
    diff=f'''    let strategy = &payload.new_strategy;
    if strategy.limits.steps == 0 || strategy.limits.elements == 0 || strategy.limits.matches == 0 {{
        return protocol::MutationOutcome::fatal("mutation.invariant", "every limit of a strategy is at least one", ["strategy".to_string()]);
    }}
    if &base.rule.strategy == strategy {{
        {noop('"The strategy is already up to date."')}
    }}
    {PATCH % "strategy: Some(strategy.clone())"}
''', inverse="    Ok(vec![change_strategy(base.rule.strategy.clone())])\n")

if __name__ == "__main__":
    for m in M:
        leaf(m)
