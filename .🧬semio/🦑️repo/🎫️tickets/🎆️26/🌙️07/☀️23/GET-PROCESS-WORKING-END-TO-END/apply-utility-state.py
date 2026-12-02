import os, re, sys
R = "/Users/ueli/Documents/semio"
os.chdir(R)
E = "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor"
FW = "🧰️framework"
files = {}
created = {}

def load(p):
    if p not in files:
        files[p] = open(p, encoding="utf-8").read()
    return files[p]

def rep(p, old, new, count=1):
    s = load(p)
    assert s.count(old) == count, (p, old[:90], s.count(old))
    files[p] = s.replace(old, new)

def after(p, anchor, add, count=1):
    rep(p, anchor, anchor + add, count)

def before(p, anchor, add, count=1):
    rep(p, anchor, add + anchor, count)

MODE = os.environ.get('MODE', 'all')
# ---------- 1. typed-operation-unit: effects, events and tasks precede the ephemeral lanes
if MODE in ('all','reorder'):
    U = FW + "/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🧾️typed-operations/📥️staging/📬️publication/📬️typed-operation-unit/🦀️.rs"
    s = load(U)
    arm = s.index("ArtifactToolCompletionValue::Emit(Ok(emit), ephemeral) => {")
    start_marker = "                } else if let Some(mutation) = ephemeral.presence.pop() {\n"
    a = s.index(start_marker, arm)
    b = s.index("                } else if !emit.child_emits.is_empty() {\n", a)
    block = s[a:b]
    assert block.count("ephemeral.window_transient.pop()") == 1 and block.count("ephemeral.transient.pop()") == 1
    s = s[:a] + s[b:]
    tail_marker = "                    }else{\n                        let copy=&mut mounted.page_publication.ui_copy;"
    assert s.count(tail_marker) == 1
    t = s.index(tail_marker)
    assert t > a
    s = s[:t] + block + s[t:]
    files[U] = s

if MODE == 'reorder':
    for p, t in files.items(): open(p,'w',encoding='utf-8').write(t)
    print('reordered'); sys.exit(0)
# ---------- 3. revert the placement workaround
PL = E + "/🫧️transient/👆️placement/🦀️.rs"
rep(PL, "        if matches!(input.command, Process3dCommand::WorldPointerDown(_)) && emit.effects.iter().any(|effect| matches!(effect, semio_plugin::Effect::SetActiveUtility { .. })) {\n            return Ok(ArtifactCommandWorkStep::Complete(emit));\n        }\n", "")

# ---------- 2a. framework contract
WE = FW + "/🔨️modules/🖱️ui/📜️declaration/📐️layout/🧭️layout-contract/🤝️window-engagement/🦀️.rs"
before(WE, "#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToValue, FromValue, semio_framework_value::RetireOwned)]\n#[serde(rename_all = \"camelCase\")]\n#[value(rename_all = \"camelCase\")]\npub struct WindowEngagement {\n",
"/// 🎯️ The utility a committed editor state asks the window to switch to: the shell applies each `revision` once and never on first sight, so a commit can return its window to a utility without a one-shot host effect.\n#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToValue, FromValue, semio_framework_value::RetireOwned)]\n#[serde(rename_all = \"camelCase\")]\n#[value(rename_all = \"camelCase\")]\npub struct WindowEngagementUtilityRequest {\n    pub utility: String,\n    pub revision: u32,\n}\n\n")
rep(WE, "    pub possible_engagements: Option<Vec<WindowEngagementPossible>>,\n}", "    pub possible_engagements: Option<Vec<WindowEngagementPossible>>,\n    #[serde(skip_serializing_if = \"Option::is_none\")]\n    #[value(skip_serializing_if = \"Option::is_none\")]\n    pub requested_utility: Option<WindowEngagementUtilityRequest>,\n}")
rep(WE, "        possible_engagements: None,\n    }\n}", "        possible_engagements: None,\n        requested_utility: None,\n    }\n}")
LC = FW + "/🔨️modules/🖱️ui/📜️declaration/📐️layout/🧭️layout-contract/🦀️.rs"
rep(LC, "    WindowEngagementToggleGroupOption, WindowOptions,\n};", "    WindowEngagementToggleGroupOption, WindowEngagementUtilityRequest, WindowOptions,\n};")
PI = FW + "/🛍️products/💻️os/🔨️modules/🔌️plugin/🦀️.rs"
rep(PI, "WindowEngagementPossible,\n    WindowEngagementSlot, WindowEngagementStatus, Axis,", "WindowEngagementPossible,\n    WindowEngagementSlot, WindowEngagementStatus, WindowEngagementUtilityRequest, Axis,")
# golden
GW = FW + "/🔨️modules/🖱️ui/🧪️tests/🔬️targets-wgpu-component-layout-layout-wire-format/🦀️.rs"
rep(GW, '\\"possibleEngagements\\":[{\\"id\\":\\"pe1\\",\\"label\\":\\"Possible\\"}]}";', '\\"possibleEngagements\\":[{\\"id\\":\\"pe1\\",\\"label\\":\\"Possible\\"}],\\"requestedUtility\\":{\\"utility\\":\\"select\\",\\"revision\\":3}}";')
rep(GW, 'possible_engagements: Some(vec![WindowEngagementPossible { id: "pe1".into(), label: "Possible".into(), detail: None, action: None }]),\n', 'possible_engagements: Some(vec![WindowEngagementPossible { id: "pe1".into(), label: "Possible".into(), detail: None, action: None }]),\n            requested_utility: Some(semio_ui_layout::layout::WindowEngagementUtilityRequest { utility: "select".into(), revision: 3 }),\n')

# ---------- 2b. schema rows, generated manifest, TS alias
RW = FW + "/🔨️modules/🧬️schema/📽️projection/📖️rows-t-z/🦀️.rs"
rep(RW, "possibleEngagements?: Array<WindowEngagementPossible>, };", "possibleEngagements?: Array<WindowEngagementPossible>, requestedUtility?: WindowEngagementUtilityRequest, };")
after(RW, '        SchemaMetadata { name: "WindowEngagementToggleGroupOption", version: 1, typescript: r####"export type WindowEngagementToggleGroupOption = { id: string, label: string, disabled?: boolean, };"#### },\n',
'        SchemaMetadata { name: "WindowEngagementUtilityRequest", version: 1, typescript: r####"export type WindowEngagementUtilityRequest = { utility: string, revision: number, };"#### },\n')
MT = FW + "/🔨️modules/🛂️manifest/🤖️generated/🪪️manifest/🟦️.ts"
rep(MT, "possibleEngagements?: Array<WindowEngagementPossible>, };", "possibleEngagements?: Array<WindowEngagementPossible>, requestedUtility?: WindowEngagementUtilityRequest, };")
after(MT, "export type WindowEngagementToggleGroupOption = { id: string, label: string, disabled?: boolean, };\n", "\nexport type WindowEngagementUtilityRequest = { utility: string, revision: number, };\n")
AD = FW + "/🔨️modules/🛂️manifest/📋️app-definition-refresh-and-context-menu/🟦️.ts"
rep(AD, "export type WindowEngagementSelectItem = GeneratedWindowEngagementSelectItem;\n", "export type WindowEngagementSelectItem = GeneratedWindowEngagementSelectItem;\nexport type WindowEngagementUtilityRequest = GeneratedWindowEngagementUtilityRequest;\n")
rep(AD, "WindowEngagementSelectItem as GeneratedWindowEngagementSelectItem", "WindowEngagementSelectItem as GeneratedWindowEngagementSelectItem, WindowEngagementUtilityRequest as GeneratedWindowEngagementUtilityRequest")

# ---------- 2c. every WindowEngagement literal gains the field
def add_field(path):
    s = load(path)
    out = []; i = 0; n = 0
    for m in re.finditer(r"possible_engagements\s*:", s):
        if s[max(0, m.start() - 4):m.start()] == "let ":
            continue
        j = m.end(); depth = 0
        while True:
            c = s[j]
            if c == '"':
                j += 1
                while s[j] != '"':
                    j += 2 if s[j] == "\\" else 1
            elif c in "([{": depth += 1
            elif c in ")]}":
                depth -= 1
                if depth < 0: break
            elif c == "," and depth == 0: break
            j += 1
        has_comma = s[j] == ","
        line_start = s.rfind("\n", 0, m.start()) + 1
        indent = s[line_start:m.start()]
        multiline = indent.strip() == ""
        end = j + 1 if has_comma else j
        ins = ("\n" + indent + "requested_utility: None,") if multiline else (" requested_utility: None,")
        if not has_comma: ins = "," + ins
        out.append(s[i:end]); out.append(ins); i = end; n += 1
    out.append(s[i:])
    files[path] = "".join(out)
    return n

import subprocess
listing = subprocess.run(["grep", "-rl", "possible_engagements", "--include=🦀️.rs", FW, "✏️s", "🌎️hub"], capture_output=True, text=True).stdout.split("\n")
skip = (WE, GW, E + "/🎭️modes/✏️edit/🪟️windows/🪚️workpiece/🦀️.rs")
total = 0
for p in listing:
    if not p or p in skip or "/target/" in p: continue
    s = open(p, encoding="utf-8").read()
    if not re.search(r"possible_engagements\s*:", s): continue
    if "WindowEngagement" not in s: continue
    total += add_field(p)
print("literal sites", total)

# ---------- 2d. process3d config
CF = E + "/🎚️config/🦀️.rs"
rep(CF, "    pub resolved_up_to: Option<usize>,\n}", "    pub resolved_up_to: Option<usize>,\n    /// 🎯️ The window the last committed utility request addresses (empty before any).\n    pub utility_request_window_id: String,\n    /// 🎯️ The utility the last committed placement asked its window to switch to.\n    pub utility_request: String,\n    /// 🎯️ Counts committed requests; the shell applies each revision once.\n    pub utility_request_revision: u32,\n}")
rep(CF, "            resolved_up_to: None,\n        }", "            resolved_up_to: None,\n            utility_request_window_id: String::new(),\n            utility_request: String::new(),\n            utility_request_revision: 0,\n        }")
rep(CF, "    pub resolved_up_to: Option<Process3dOptionalCursor>,\n}", "    pub resolved_up_to: Option<Process3dOptionalCursor>,\n    #[value(skip_serializing_if = \"Option::is_none\")]\n    pub utility_request_window_id: Option<String>,\n    #[value(skip_serializing_if = \"Option::is_none\")]\n    pub utility_request: Option<String>,\n    #[value(skip_serializing_if = \"Option::is_none\")]\n    pub utility_request_revision: Option<u32>,\n}")
rep(CF, "        if other.resolved_up_to.is_some() {\n            self.resolved_up_to = other.resolved_up_to;\n        }\n", "        if other.resolved_up_to.is_some() {\n            self.resolved_up_to = other.resolved_up_to;\n        }\n        if other.utility_request_window_id.is_some() {\n            self.utility_request_window_id = other.utility_request_window_id;\n        }\n        if other.utility_request.is_some() {\n            self.utility_request = other.utility_request;\n        }\n        if other.utility_request_revision.is_some() {\n            self.utility_request_revision = other.utility_request_revision;\n        }\n")
rep(CF, "            next.resolved_up_to = value.value.clone();\n        }\n", "            next.resolved_up_to = value.value.clone();\n        }\n        if let Some(value) = &self.utility_request_window_id {\n            next.utility_request_window_id = value.clone();\n        }\n        if let Some(value) = &self.utility_request {\n            next.utility_request = value.clone();\n        }\n        if let Some(value) = &self.utility_request_revision {\n            next.utility_request_revision = *value;\n        }\n")
rep(CF, "&& self.contributions_json.is_none() && self.resolved_up_to.is_none()", "&& self.contributions_json.is_none() && self.resolved_up_to.is_none() && self.utility_request_window_id.is_none() && self.utility_request.is_none() && self.utility_request_revision.is_none()")
rep(CF, "            resolved_up_to: self.resolved_up_to.as_ref().map(|_| Process3dOptionalCursor { value: base.resolved_up_to.clone() }),\n", "            resolved_up_to: self.resolved_up_to.as_ref().map(|_| Process3dOptionalCursor { value: base.resolved_up_to.clone() }),\n            utility_request_window_id: self.utility_request_window_id.as_ref().map(|_| base.utility_request_window_id.clone()),\n            utility_request: self.utility_request.as_ref().map(|_| base.utility_request.clone()),\n            utility_request_revision: self.utility_request_revision.as_ref().map(|_| base.utility_request_revision),\n")
before(CF, "/// 🔢️ [`Process3dConfig`]'s operation enum", "/// 🎯️ Payload of [`Process3dConfigMutation::SetUtilityRequest`]: the placement commit asks `window_id` to switch to `utility`; `revision` makes the request apply once.\n#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::RetireOwned, semio_framework_value::NativeReceive, semio_framework_value::CanonicalJsonTree)]\n#[canonical_json(owner = semio_framework_pack_json)]\npub struct Process3dConfigSetUtilityRequest {\n    pub window_id: String,\n    pub utility: String,\n    pub revision: u32,\n}\n\n")
rep(CF, "    #[dsl(key = \"cursor\")]\n    SetCursor(Process3dConfigSetCursor),\n}", "    #[dsl(key = \"cursor\")]\n    SetCursor(Process3dConfigSetCursor),\n    #[dsl(key = \"utility-request\")]\n    SetUtilityRequest(Process3dConfigSetUtilityRequest),\n}")
before(CF, "    ];\n\n    fn descriptor(&self)", "        protocol::MutationLeafDescriptor {\n            schema_version: 1,\n            owner: \"" + E + "/🎚️config/🎯️set-utility-request\",\n            semantic_kind: \"set-utility-request\",\n            display_name: \"Set Utility Request\",\n            emoji: \"🎯️\",\n            aggregate_variant: \"SetUtilityRequest\",\n            payload_schema: \"🧬️schema/🔣️.json\",\n            text_opcode: None,\n            binary_tag: None,\n            invertibility: protocol::MutationInvertibility::ExplicitMutation,\n            diff_participation: protocol::MutationDiffParticipation::Detect,\n            outcome_classes: &[protocol::MutationOutcomeClass::Applied],\n            composition: protocol::MutationComposition::Atomic,\n            required_language_surfaces: &[protocol::MutationLanguageSurface::Rust, protocol::MutationLanguageSurface::JsonSchema],\n        },\n")
rep(CF, "            Process3dConfigMutation::SetCursor(Process3dConfigSetCursor{ .. }) => &Self::DESCRIPTORS[4],\n", "            Process3dConfigMutation::SetCursor(Process3dConfigSetCursor{ .. }) => &Self::DESCRIPTORS[4],\n            Process3dConfigMutation::SetUtilityRequest(Process3dConfigSetUtilityRequest{ .. }) => &Self::DESCRIPTORS[5],\n")
s = load(CF)
m = re.search(r"            Process3dConfigMutation::SetCursor\(Process3dConfigSetCursor\{ value \}\) => Process3dConfigDiff \{[^\n]*\n", s)
files[CF] = s[:m.end()] + "            Process3dConfigMutation::SetUtilityRequest(Process3dConfigSetUtilityRequest{ window_id, utility, revision }) => Process3dConfigDiff {\n                utility_request_window_id: (base.utility_request_window_id != *window_id).then(|| window_id.clone()),\n                utility_request: (base.utility_request != *utility).then(|| utility.clone()),\n                utility_request_revision: (base.utility_request_revision != *revision).then_some(*revision),\n                ..Default::default()\n            },\n" + s[m.end():]
rep(CF, "Process3dConfigMutation::SetCursor(Process3dConfigSetCursor{ value: base.resolved_up_to }),\n", "Process3dConfigMutation::SetCursor(Process3dConfigSetCursor{ value: base.resolved_up_to }),\n            Process3dConfigMutation::SetUtilityRequest(Process3dConfigSetUtilityRequest{ .. }) => Process3dConfigMutation::SetUtilityRequest(Process3dConfigSetUtilityRequest{ window_id: base.utility_request_window_id.clone(), utility: base.utility_request.clone(), revision: base.utility_request_revision }),\n")
rep(CF, "        protocol::os_spr::protocol_laws::assert_mutation_inverse_sum_law(&Process3dConfigMutation::SetCursor(Process3dConfigSetCursor{ value: Some(2) }), &base).await;\n", "        protocol::os_spr::protocol_laws::assert_mutation_inverse_sum_law(&Process3dConfigMutation::SetCursor(Process3dConfigSetCursor{ value: Some(2) }), &base).await;\n        protocol::os_spr::protocol_laws::assert_mutation_inverse_sum_law(&Process3dConfigMutation::SetUtilityRequest(Process3dConfigSetUtilityRequest{ window_id: \"w\".into(), utility: \"select\".into(), revision: 1 }), &base).await;\n")

CT = E + "/🎚️config/🧪️tests/🔬️unit/🦀️.rs"
after(CT, "    semio_os_store_test_support::assert_op_line_round_trip(&Process3dConfigMutation::SetCursor(Process3dConfigSetCursor{ value: None }));\n", "    semio_os_store_test_support::assert_op_line_round_trip(&Process3dConfigMutation::SetUtilityRequest(Process3dConfigSetUtilityRequest{ window_id: \"w\".into(), utility: \"select\".into(), revision: 2 }));\n")
s = load(CT)
s += "\n/// 🎯️ The committed utility request is view state: it defaults to none, applies as one diff, round-trips the config codecs and inverts to the base request.\n#[semio_framework_async_macros::async_test]\nasync fn the_utility_request_is_committed_view_state_in_the_config() {\n    use pack::snapshot::ArtifactPack;\n    let base = Process3dConfig::default();\n    assert_eq!((base.utility_request_window_id.as_str(), base.utility_request.as_str(), base.utility_request_revision), (\"\", \"\", 0));\n    let request = Process3dConfigMutation::SetUtilityRequest(Process3dConfigSetUtilityRequest{ window_id: \"w\".into(), utility: \"select\".into(), revision: 1 });\n    let next = protocol::apply_diff_cold(&request.diff(&base).into_parts().0, &base).expect(\"the config diff applies\");\n    assert_eq!((next.utility_request_window_id.as_str(), next.utility_request.as_str(), next.utility_request_revision), (\"w\", \"select\", 1));\n    assert_eq!(request.inverse(&base).expect(\"valid retained mutation inverse fixture\"), vec![Process3dConfigMutation::SetUtilityRequest(Process3dConfigSetUtilityRequest{ window_id: String::new(), utility: String::new(), revision: 0 })]);\n    semio_os_store_test_support::assert_dsl_round_trip(&next);\n    assert_eq!(Process3dConfig::decode_pack(&next.encode_pack()).expect(\"decode\"), next);\n}\n"
files[CT] = s

# schema leaf
SD = E + "/🎚️config/🧬️schema/"
rep(SD + "🦀️.rs", "    pub resolved_up_to: Option<usize>,\n}", "    pub resolved_up_to: Option<usize>,\n    #[state(config)]\n    pub utility_request_window_id: String,\n    #[state(config)]\n    pub utility_request: String,\n    #[state(config)]\n    pub utility_request_revision: u32,\n}")
rep(SD + "🔗️.graphql", "  resolvedUpTo: Int @state(class: CONFIG)\n", "  resolvedUpTo: Int @state(class: CONFIG)\n  utilityRequestWindowId: String! @state(class: CONFIG)\n  utilityRequest: String! @state(class: CONFIG)\n  utilityRequestRevision: Int! @state(class: CONFIG)\n")
rep(SD + "🛰️.proto", "  optional uint64 resolved_up_to = 13;\n", "  optional uint64 resolved_up_to = 13;\n  // @state config\n  string utility_request_window_id = 14;\n  // @state config\n  string utility_request = 15;\n  // @state config\n  uint32 utility_request_revision = 16;\n")
rep(SD + "🔣️.json", '    "contributionsJson"\n  ],', '    "contributionsJson",\n    "utilityRequestWindowId",\n    "utilityRequest",\n    "utilityRequestRevision"\n  ],')
rep(SD + "🔣️.json", '      "minimum": 0,\n      "x-semio-state": "config"\n    }\n  }\n}', '      "minimum": 0,\n      "x-semio-state": "config"\n    },\n    "utilityRequestWindowId": {\n      "type": "string",\n      "x-semio-state": "config"\n    },\n    "utilityRequest": {\n      "type": "string",\n      "x-semio-state": "config"\n    },\n    "utilityRequestRevision": {\n      "type": "integer",\n      "format": "uint32",\n      "minimum": 0,\n      "x-semio-state": "config"\n    }\n  }\n}')
rep(SD + "🟦️.ts", "  resolvedUpTo?: number | null;\n}", "  resolvedUpTo?: number | null;\n  /** 🎯️ @state config */\n  utilityRequestWindowId: string;\n  /** 🏹️ @state config */\n  utilityRequest: string;\n  /** 🔢️ @state config */\n  utilityRequestRevision: number;\n}")
rep(SD + "🟦️.ts", '"contributionsJson", "resolvedUpTo"]);', '"contributionsJson", "resolvedUpTo", "utilityRequestWindowId", "utilityRequest", "utilityRequestRevision"]);')
rep(SD + "🟦️.ts", '`${at}.resolvedUpTo`, {"minimum": 0})),\n  };', '`${at}.resolvedUpTo`, {"minimum": 0})),\n    utilityRequestWindowId: process3dConfigGuardString(row["utilityRequestWindowId"], `${at}.utilityRequestWindowId`),\n    utilityRequest: process3dConfigGuardString(row["utilityRequest"], `${at}.utilityRequest`),\n    utilityRequestRevision: process3dConfigGuardInteger(row["utilityRequestRevision"], `${at}.utilityRequestRevision`, {"minimum": 0}),\n  };')

# store preparation
SP = E + "/📬️store-preparation/🦀️.rs"
rep(SP, "[config.engagement_input.len(), config.sun_color.len(), config.contributions_json.len()]", "[config.engagement_input.len(), config.sun_color.len(), config.contributions_json.len(), config.utility_request_window_id.len(), config.utility_request.len()]")
rep(SP, "        Process3dConfigMutation::SetContributions(Process3dConfigSetContributions{ json }) => json.len(),\n", "        Process3dConfigMutation::SetContributions(Process3dConfigSetContributions{ json }) => json.len(),\n        Process3dConfigMutation::SetUtilityRequest(Process3dConfigSetUtilityRequest{ window_id, utility, .. }) => window_id.len() + utility.len(),\n")
rep(SP, "        Process3dConfigMutation::SetCursor(Process3dConfigSetCursor{ .. }) => Process3dConfigMutation::SetCursor(Process3dConfigSetCursor{ value: base.resolved_up_to }),\n", "        Process3dConfigMutation::SetCursor(Process3dConfigSetCursor{ .. }) => Process3dConfigMutation::SetCursor(Process3dConfigSetCursor{ value: base.resolved_up_to }),\n        Process3dConfigMutation::SetUtilityRequest(Process3dConfigSetUtilityRequest{ .. }) => Process3dConfigMutation::SetUtilityRequest(Process3dConfigSetUtilityRequest{ window_id: base.utility_request_window_id.clone(), utility: base.utility_request.clone(), revision: base.utility_request_revision }),\n")
rep(SP, "        Process3dConfigMutation::SetCursor(Process3dConfigSetCursor{ value }) => post.resolved_up_to = *value,\n", "        Process3dConfigMutation::SetCursor(Process3dConfigSetCursor{ value }) => post.resolved_up_to = *value,\n        Process3dConfigMutation::SetUtilityRequest(Process3dConfigSetUtilityRequest{ window_id, utility, revision }) => {\n            post.utility_request_window_id = window_id.clone();\n            post.utility_request = utility.clone();\n            post.utility_request_revision = *revision;\n        }\n")

# editor root imports
ER = E + "/🦀️.rs"
s = load(ER)
m = re.search(r"use semio_s_artifact_process_process3d_config::\{([^}]*)\};", s)
assert "Process3dConfigSetCursor" in m.group(1)
files[ER] = s[:m.end(1)] + ", Process3dConfigSetUtilityRequest" + s[m.end(1):]
HN = E + "/🧪️harness/🦀️.rs"
s = load(HN)
m = re.search(r"use semio_s_artifact_process_process3d_config::\{([^}]*)\};", s)
files[HN] = s[:m.end(1)] + ", Process3dConfigSetUtilityRequest" + s[m.end(1):] if "Process3dConfigSetUtilityRequest" not in m.group(1) else s

# ---------- 2e. workpiece projection + mutation
WP = E + "/🎭️modes/✏️edit/🪟️windows/🪚️workpiece/🦀️.rs"
rep(WP, "use semio_s_artifact_process_process3d_config::Process3dConfig;", "use semio_s_artifact_process_process3d_config::{Process3dConfig, Process3dConfigMutation, Process3dConfigSetUtilityRequest};")
rep(WP, "use semio_plugin::WindowEngagementStatus;\n", "use semio_plugin::WindowEngagementStatus;\nuse semio_plugin::WindowEngagementUtilityRequest;\n")
rep(WP, "        possible_engagements: None,\n    }\n}\n//#endregion 🔖️Engagement", "        possible_engagements: None,\n        requested_utility: None,\n    }\n}\n\n/// 🎯️ The committed utility request addressed to `window_id`, as the window's engagement projects it.\npub fn requested_utility(config: &Process3dConfig, window_id: &str) -> Option<WindowEngagementUtilityRequest> {\n    (config.utility_request_revision > 0 && config.utility_request_window_id == window_id).then(|| WindowEngagementUtilityRequest { utility: config.utility_request.clone(), revision: config.utility_request_revision })\n}\n//#endregion 🔖️Engagement")
rep(WP, "utility_id: utility.into() })\n}\n//#endregion 🔖️Constants", "utility_id: utility.into() })\n}\n\n/// 🎯️ Commits the request to switch the exact Workpiece addressed by the host to `utility`, in the same emit as the commit that asks for it.\npub fn utility_request_mutation(view: Option<&semio_plugin::ViewModel>, config: &Process3dConfig, utility: &str) -> Option<Process3dConfigMutation> {\n    let view = view?;\n    let id = view.window_id.as_deref()?;\n    view.window_instances.iter().any(|window| window.id == id && window.window_kind_id == PROCESS_3D_PLAY_WINDOW_MAIN)\n        .then(|| Process3dConfigMutation::SetUtilityRequest(Process3dConfigSetUtilityRequest { window_id: id.into(), utility: utility.into(), revision: config.utility_request_revision.saturating_add(1) }))\n}\n//#endregion 🔖️Constants")

IM = E + "/🪟️editor-impl/🦀️.rs"
rep(IM, "        HashMap::from([(workpiece::PROCESS_3D_PLAY_WINDOW_MAIN.into(), workpiece::engagement(doc.snapshot, cfg.snapshot, active_utility, process3d_labels(view_state)))])\n",
"        let main = workpiece::PROCESS_3D_PLAY_WINDOW_MAIN;\n        std::iter::once(main).chain(view_state.window_instances.iter().filter(|window| window.window_kind_id == main).map(|window| window.id.as_str()))\n            .map(|id| (id.to_owned(), WindowEngagement { requested_utility: workpiece::requested_utility(cfg.snapshot, id), ..workpiece::engagement(doc.snapshot, cfg.snapshot, active_utility, process3d_labels(view_state)) }))\n            .collect()\n")
rep(IM, "view_state: &semio_plugin::ViewModel) -> HashMap<String, semio_plugin::WindowEngagement> {", "view_state: &semio_plugin::ViewModel) -> HashMap<String, semio_plugin::WindowEngagement> {\n        use semio_plugin::WindowEngagement;")

# world commands
WC = E + "/🎮️commands/🌍️world/🦀️.rs"
rep(WC, "use semio_s_artifact_process_process3d_modes::windows::workpiece::{placement, set_active_utility_effect};", "use semio_s_artifact_process_process3d_modes::windows::workpiece::{placement, set_active_utility_effect, utility_request_mutation};")
rep(WC, '        let effects = set_active_utility_effect(Some(ctx.view_state()?), "select").into_iter().collect();\n        match step {\n            Some(step) => world_emit("worldPointerDown", doc, cfg, step, effects),\n            None if utility == placement::PLACE_CAPABILITY_UTILITY => Ok(Emit { effects, ..Default::default() }),',
 '        let requests: Vec<Process3dConfigMutation> = utility_request_mutation(Some(ctx.view_state()?), cfg.snapshot, "select").into_iter().collect();\n        match step {\n            Some(step) => world_emit("worldPointerDown", doc, cfg, step, requests),\n            None if utility == placement::PLACE_CAPABILITY_UTILITY => Ok(Emit { config_mutations: requests, ..Default::default() }),')
rep(WC, "step: ProcessStep, effects: Vec<Effect>) -> Result<Emit<Process3dMutation, Process3dConfigMutation>, Fault> {\n    let placed", "step: ProcessStep, requests: Vec<Process3dConfigMutation>) -> Result<Emit<Process3dMutation, Process3dConfigMutation>, Fault> {\n    let mut placed")
rep(WC, "    Ok(Emit { config_mutations: placed.config_mutations, effects, ..semio_plugin::app::gesture_emit(committed, seed) })", "    placed.config_mutations.extend(requests);\n    Ok(Emit { config_mutations: placed.config_mutations, ..semio_plugin::app::gesture_emit(committed, seed) })")

# ---------- tests: interaction behaviour
IB = E + "/🧪️tests/🎮️interaction-behavior/🦀️.rs"
rep(IB, '''    assert!(
        result.requested_effects.iter().any(|effect| matches!(effect, Effect::SetActiveUtility { utility_id, .. } if utility_id == "select")),
        "placing a step must hand the host a SetActiveUtility(select) effect so the click-to-place utility disengages",
    );''', '''    assert!(!result.requested_effects.iter().any(|effect| matches!(effect, Effect::SetActiveUtility { .. })), "placing a step commits its utility request as state, never as a one-shot host effect");
    assert_eq!(requested_utility(&mut app, &main_window_view()), Some(("select".into(), 1)), "placing a step commits the request to disengage the click-to-place utility");''')
rep(IB, '''    assert!(overlap || !hover_first || !receipt.lanes.contains(&semio_plugin::app::TypedOperationResultLane::WindowTransient), "the disarm effect must not share its operation with a window-transient publication: the retained publication chain delivers the effect page after the transient one, and the browser lost it");
    assert!(result.requested_effects.iter().any(|effect| matches!(effect, Effect::SetActiveUtility { utility_id, .. } if utility_id == "select")), "the commit disarms back to select");''', '''    assert!(receipt.lanes.contains(&semio_plugin::app::TypedOperationResultLane::Config), "the commit publishes its utility request on the config lane");
    assert!(!result.requested_effects.iter().any(|effect| matches!(effect, Effect::SetActiveUtility { .. })), "the commit disarms through committed state, not a host effect");
    assert_eq!(requested_utility(&mut app, &browser_view(armed)), Some(("select".into(), 1)), "the commit disarms back to select");''')
rep(IB, '''    assert!(result.requested_effects.iter().any(|effect| matches!(effect, Effect::SetActiveUtility { utility_id, .. } if utility_id == "select")), "{utility}: the commit returns the window to select");''', '''    assert!(!result.requested_effects.iter().any(|effect| matches!(effect, Effect::SetActiveUtility { .. })), "{utility}: the return is committed state, not a host effect");
    assert_eq!(requested_utility(&mut app, &browser_view(utility)), Some(("select".into(), 1)), "{utility}: the commit returns the window to select");''')
rep(IB, '''    let view: semio_plugin::ViewModel = serde_json::from_value(view).expect("browser view");
    let metadata = semio_plugin::ActionMeta { view_state: Some(std::sync::Arc::new(view)), ..artifact_app_laws::meta("local") };''', '''    let view: semio_plugin::ViewModel = serde_json::from_value(view).expect("browser view");
    let probe = view.clone();
    let metadata = semio_plugin::ActionMeta { view_state: Some(std::sync::Arc::new(view)), ..artifact_app_laws::meta("local") };''')
rep(IB, '''    assert!(result.requested_effects.iter().any(|effect| matches!(effect, Effect::SetActiveUtility { utility_id, .. } if utility_id == "select")), "{utility}: the deferred commit still returns the window to select");''', '''    assert_eq!(requested_utility(&mut app, &probe), Some(("select".into(), 1)), "{utility}: the deferred commit still returns the window to select");''')
rep(IB, "//#region 🔖️PlacementUtilityReturn\n", '''//#region 🔖️PlacementUtilityReturn
/// 🎯️ The utility request the window's engagement projects, as the shell reads it: `(utility, revision)`.
fn requested_utility(app: &mut context::Process3dApp, view: &semio_plugin::ViewModel) -> Option<(String, u32)> {
    let engagements = semio_framework_async::poll::resolve_ready(app.window_engagements(view));
    engagements.get(view.window_id.as_deref()?)?.requested_utility.as_ref().map(|request| (request.utility.clone(), request.revision))
}

/// 🧭️ Publication order law: no host may observe a commit's window transient before its effect, so every durable and host lane precedes the ephemeral lanes. Arming publishes one effect and one placement-hover transient.
#[semio_framework_async_macros::async_test]
async fn a_commit_publishes_its_effect_page_before_its_window_transient_page() {
    let mut app = app_with_registry();
    let args = semio_framework_pack_json::from_json_str::<DslValue>(r#"{"machineId":"saw","capabilityId":"cut"}"#, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let metadata = semio_plugin::ActionMeta { view_state: Some(std::sync::Arc::new(browser_view("select"))), ..artifact_app_laws::meta("local") };
    let admitted = semio_framework_async::poll::resolve_ready(artifact_app_laws::dispatch_fixture_action(&mut app.0, "placeCapability", Some(args), &metadata, &mut artifact_app_laws::fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close)).expect("dispatch action");
    semio_framework_async::poll::resolve_ready(semio_plugin::app::settle_framework_reserved_admission(&mut app.0, admitted, app.1.cx())).expect("settle reserved action");
    let receipt = context::settle(&mut app);
    let position = |wanted| receipt.lanes.iter().position(|lane| *lane == wanted);
    let effect = position(semio_plugin::app::TypedOperationResultLane::Effect).expect("arming publishes its SetActiveUtility effect page");
    let transient = position(semio_plugin::app::TypedOperationResultLane::WindowTransient).expect("arming publishes its placement-hover window transient page");
    assert!(effect < transient, "the effect page must be host-visible before the window transient page: {:?}", receipt.lanes);
}

''')

# workpiece unit test
WU = E + "/🎭️modes/✏️edit/🪟️windows/🪚️workpiece/🧪️tests/🔬️unit/🦀️.rs"
rep(WU, "    let render = |app: &mut context::Process3dApp, view: &ViewModel| {\n        let tree = context::render_with_view(app, PROCESS_3D_PLAY_BODY_MAIN, view);", "    let requested = |app: &mut context::Process3dApp, view: &ViewModel| {\n        use semio_plugin::PluginApp;\n        semio_framework_async::poll::resolve_ready(app.window_engagements(view)).get(view.window_id.as_deref().unwrap()).and_then(|engagement| engagement.requested_utility.as_ref().map(|request| (request.utility.clone(), request.revision)))\n    };\n    let render = |app: &mut context::Process3dApp, view: &ViewModel| {\n        let tree = context::render_with_view(app, PROCESS_3D_PLAY_BODY_MAIN, view);")
rep(WU, '''    let (receipt, effects) = action(&mut application, &second, "worldPointerDown", serde_json::json!({ "position": position, "windowId": primary_id }));
    assert!(context::published_a_document_mutation(&receipt));
    assert_eq!(effects, vec![(sibling_id.to_owned(), "select".to_owned())]);''', '''    let (receipt, effects) = action(&mut application, &second, "worldPointerDown", serde_json::json!({ "position": position, "windowId": primary_id }));
    assert!(context::published_a_document_mutation(&receipt));
    assert!(effects.is_empty());
    assert_eq!(requested(&mut application, &second).map(|request| request.0), Some("select".to_owned()), "the sibling window is the one asked to return to select");
    assert_eq!(requested(&mut application, &view), None, "the other window is not asked");''')
rep(WU, '''    let (receipt, effects) = click(&mut application);
    assert!(context::published_a_document_mutation(&receipt));
    assert_eq!(effects, select_effect);''', '''    let (receipt, effects) = click(&mut application);
    assert!(context::published_a_document_mutation(&receipt));
    assert!(effects.is_empty());
    let floor = requested(&mut application, &view).expect("the commit asks its window to return to select");
    assert_eq!(floor.0, "select");''')
rep(WU, '''    assert!(!context::published_a_document_mutation(&receipt), "stock constraints are checked again at commit");
    assert_eq!(effects, select_effect);''', '''    assert!(!context::published_a_document_mutation(&receipt), "stock constraints are checked again at commit");
    assert!(effects.is_empty());
    assert!(requested(&mut application, &view).is_some_and(|request| request.1 > floor.1), "the refused commit still asks its window to return to select");''')

# ---------- shell (TS)
SH = FW + "/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost"
created[SH + "/🎯️requested-utility/🟦️.ts"] = '''// #region 🧲️Header
// 🎨️ framework/products/os/modules/renderer/engine/elements/ShellHost/requested-utility/component.ts
/** 🎯️ Applies the utility a committed editor state asks a window to switch to, once per revision. */
// #endregion 🧲️Header

import type { WindowEngagement } from "@semio-tech/framework";

/** 📒️ The last request revision the shell saw per window: the first sight of a window only records. */
export type RequestedUtilityLedgerV1 = Map<string, number>;

/** 🎯️ Writes each window's requested utility whose revision is newer than the ledger's; a first sight records the revision without applying it. */
export function applyRequestedUtilitiesV1(ledger: RequestedUtilityLedgerV1, engagements: Readonly<Record<string, WindowEngagement>>, writeUtilityRegister: (windowId: string, utilityId: string | null, expectedGeneration: number | null) => unknown): void {
  for (const [windowId, engagement] of Object.entries(engagements)) {
    const request = engagement.requestedUtility;
    const revision = request?.revision ?? 0;
    const seen = ledger.get(windowId);
    if (seen === undefined || revision > seen) ledger.set(windowId, revision);
    if (seen !== undefined && request !== undefined && revision > seen) writeUtilityRegister(windowId, request.utility || null, null);
  }
}
'''
CR = SH + "/🔁️contributions-refresh/🟦️.ts"
rep(CR, 'import type { ShellCoreAfterFocusAndInput } from "../🎮️focus-and-input/🟦️.tsx";', 'import type { ShellCoreAfterFocusAndInput } from "../🎮️focus-and-input/🟦️.tsx";\nimport { applyRequestedUtilitiesV1, type RequestedUtilityLedgerV1 } from "../🎯️requested-utility/🟦️.ts";\nimport type { WindowEngagement } from "@semio-tech/framework";')
rep(CR, "    activeUtilityByWindowIdRef, activeWindowIdRef, shellStateRef, injectActiveTool, resolvedTargetViewState\n  } = core;\n", "    activeUtilityByWindowIdRef, activeWindowIdRef, shellStateRef, injectActiveTool, resolvedTargetViewState, writeUtilityRegister\n  } = core;\n  const requestedUtilityLedgerRef = useRef<RequestedUtilityLedgerV1>(new Map());\n")
rep(CR, "      publishUiRefreshSectionsV1(cache, browserActorForSessionV1(nextSession));\n", "      publishUiRefreshSectionsV1(cache, browserActorForSessionV1(nextSession));\n      applyRequestedUtilitiesV1(requestedUtilityLedgerRef.current, (cache.get(\"engagements\")?.value as Readonly<Record<string, WindowEngagement>> | undefined) ?? {}, writeUtilityRegister);\n")
created[FW + "/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🎯️requested-utility/🟦️.ts"] = '''/** 🎯️ A committed utility request applies once per revision, never on first sight. */
import { describe, expect, it } from "vitest";
import type { WindowEngagement } from "@semio-tech/framework";
import { applyRequestedUtilitiesV1 } from "../../🧱️elements/🏛️ShellHost/🎯️requested-utility/🟦️.ts";

const engagement = (revision?: number): WindowEngagement => (revision === undefined ? {} : { requestedUtility: { utility: "select", revision } });

describe("requested utility", () => {
  it("records the first sight, applies a newer revision once and ignores a repeat", () => {
    const ledger = new Map<string, number>();
    const written: Array<readonly [string, string | null]> = [];
    const write = (windowId: string, utilityId: string | null) => written.push([windowId, utilityId]);
    applyRequestedUtilitiesV1(ledger, { w: engagement(4) }, write);
    expect(written).toEqual([]);
    applyRequestedUtilitiesV1(ledger, { w: engagement(4) }, write);
    expect(written).toEqual([]);
    applyRequestedUtilitiesV1(ledger, { w: engagement(5) }, write);
    applyRequestedUtilitiesV1(ledger, { w: engagement(5) }, write);
    expect(written).toEqual([["w", "select"]]);
  });

  it("applies the first request of a window that was first seen without one", () => {
    const ledger = new Map<string, number>();
    const written: Array<readonly [string, string | null]> = [];
    const write = (windowId: string, utilityId: string | null) => written.push([windowId, utilityId]);
    applyRequestedUtilitiesV1(ledger, { w: engagement() }, write);
    applyRequestedUtilitiesV1(ledger, { w: engagement(1) }, write);
    expect(written).toEqual([["w", "select"]]);
  });
});
'''

# ---------- wgpu shell
WG = FW + "/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging"
rep(WG + "/🔲️windows/🧬️component/🦀️.rs", "    pub window_engagements: HashMap<String, WindowEngagement>,\n", "    pub window_engagements: HashMap<String, WindowEngagement>,\n    /// 🎯️ The last utility-request revision seen per window; a window's first sight records without applying.\n    pub utility_request_revisions: HashMap<String, u32>,\n")
rep(WG + "/🐙️state/🧩️session-and-topology/🦀️.rs", "                window_engagements: HashMap::new(),\n", "                window_engagements: HashMap::new(),\n                utility_request_revisions: HashMap::new(),\n")
rep(WG + "/🔲️windows/🧰️window-actions-and-commands/🦀️.rs", "    /// 🎯️ An explicit guest arm is idempotent and only a changed activation advances its tutorial.\n", "    /// 🎯️ Applies each window's committed utility request once per revision; a window's first sight only records its revision.\n    pub fn apply_requested_utilities(&mut self, chrome: &mut ChromeState, docs: &mut DocumentState) {\n        let mut due = Vec::new();\n        for (window_id, engagement) in &self.window_engagements {\n            let request = engagement.requested_utility.as_ref();\n            let revision = request.map_or(0, |request| request.revision);\n            let seen = self.utility_request_revisions.get(window_id).copied();\n            if seen.is_none_or(|seen| revision > seen) {\n                self.utility_request_revisions.insert(window_id.clone(), revision);\n            }\n            if let (Some(seen), Some(request)) = (seen, request) {\n                if revision > seen {\n                    due.push((window_id.clone(), request.utility.clone()));\n                }\n            }\n        }\n        for (window_id, utility) in due {\n            self.set_active_utility(&window_id, (!utility.is_empty()).then_some(utility.as_str()), chrome, docs);\n        }\n    }\n\n    /// 🎯️ An explicit guest arm is idempotent and only a changed activation advances its tutorial.\n")
DM = WG + "/🔲️windows/⚓️dock-model-and-measures/🦀️.rs"
s = load(DM)
i = s.index("pub async fn refresh_window_engagements")
j = s.index("faults: &mut Vec", i)
print("signature tail:", s[j:j+260].replace("\n", " "))
files[DM] = s
SS = WG + "/🪝️window-actions/🧩️session-and-topology/🦀️.rs"
rep(SS, "read_ahead.engagements.take(), &mut faults, &mut self.docs).await?;", "read_ahead.engagements.take(), &mut faults, &mut self.docs).await?;\n            self.windows.apply_requested_utilities(&mut self.chrome, &mut self.docs);")
WT = FW + "/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🧪️tests/🎬️wgpu-window-actions-search-panes/🦀️.rs"
rep(WT, "#[test]\nfn malformed_engagements_retire_the_transport_lease_and_preserve_the_last_valid_snapshot() {", '''#[test]
fn a_requested_utility_applies_once_per_revision_and_never_on_first_sight() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let fixture = engagements_fixture();
    let mut shell = actions_shell();
    let mut faults = Vec::new();
    shell.windows.install_window_engagements_section(engagements_section_document(&fixture["section"], 44), &mut faults, &mut shell.docs).expect("the canonical section installs");
    let request = |revision| Some(semio_ui_layout::layout::WindowEngagementUtilityRequest { utility: "select".into(), revision });
    shell.windows.window_engagements.get_mut("pane-top").expect("the engagement").requested_utility = request(4);
    shell.windows.apply_requested_utilities(&mut shell.chrome, &mut shell.docs);
    assert_eq!(shell.windows.active_utility_for_window("pane-top"), None, "a first sight only records");
    shell.windows.set_active_utility("pane-top", Some("cut"), &mut shell.chrome, &mut shell.docs);
    shell.windows.apply_requested_utilities(&mut shell.chrome, &mut shell.docs);
    assert_eq!(shell.windows.active_utility_for_window("pane-top"), Some("cut"), "a repeated revision never re-applies");
    shell.windows.window_engagements.get_mut("pane-top").expect("the engagement").requested_utility = request(5);
    shell.windows.apply_requested_utilities(&mut shell.chrome, &mut shell.docs);
    assert_eq!(shell.windows.active_utility_for_window("pane-top"), Some("select"), "a newer revision applies");
    shell.windows.set_active_utility("pane-top", Some("cut"), &mut shell.chrome, &mut shell.docs);
    shell.windows.apply_requested_utilities(&mut shell.chrome, &mut shell.docs);
    assert_eq!(shell.windows.active_utility_for_window("pane-top"), Some("cut"), "a revision applies once");
}

#[test]
fn malformed_engagements_retire_the_transport_lease_and_preserve_the_last_valid_snapshot() {''')

# ---------- framework law (source order)
SA = FW + "/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️app-typed-command-full-operation/🧾️source-rejection-anchors-and-host-lane/🦀️.rs"
rep(SA, "    #[test]\n    fn language_neutral_renderer_page_and_exact_ack_have_bounded_stable_wire_fields() {", '''    /// 🧭️ Stepwise publication law: a commit's lane pages become host-visible durable lanes first, then effects, events and tasks, then the ephemeral presence, transient and window-transient lanes, then the ui and terminal pages, so no host observes a commit's transient without its effects.
    #[test]
    fn a_commit_publishes_its_effect_event_and_task_pages_before_its_ephemeral_pages() {
        let source = instance_source();
        let publisher_start = source.rfind("fn publish_mounted_typed_operation_unit").expect("production one-page publisher");
        let publisher_end = source[publisher_start..].find("pub async fn advance_typed_operation_publication_one").map(|offset| publisher_start + offset).expect("publisher end");
        let publisher = &source[publisher_start..publisher_end];
        let emit = &publisher[publisher.find("ArtifactToolCompletionValue::Emit(Ok(emit), ephemeral) => {").expect("the commit arm")..];
        let at = |marker: &str| emit.find(marker).unwrap_or_else(|| panic!("the commit arm lost {marker}"));
        let host_lanes = [at("typed_effect_outbox.push"), at("typed_event_outbox.push"), at("spawn_task(")].into_iter().max().unwrap();
        let ephemeral = [at("ephemeral.presence.pop()"), at("ephemeral.transient.pop()"), at("ephemeral.window_transient.pop()")];
        assert!(ephemeral.iter().all(|lane| host_lanes < *lane), "an ephemeral lane publishes before an effect, event or task page");
        assert!(ephemeral.iter().all(|lane| *lane < at("typed_ui_outbox.push")), "the ui page publishes before an ephemeral lane");
        assert!(at("admit_apply_batch") < host_lanes, "a durable lane publishes after an effect page");
    }

    #[test]
    fn language_neutral_renderer_page_and_exact_ack_have_bounded_stable_wire_fields() {''')

for p, s in files.items():
    pass
if "--dry" in sys.argv:
    print("dry ok", len(files)); sys.exit(0)
for p, s in files.items():
    open(p, "w", encoding="utf-8").write(s)
for p, s in created.items():
    os.makedirs(os.path.dirname(p), exist_ok=True)
    open(p, "w", encoding="utf-8").write(s)
print("applied", len(files), "edited", len(created), "created")
