import sys,os
sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)))
from ws14_edit import edit
E="✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/"
edit(E+"🎮️commands/📦️packages/🦀️rust/🦀️.rs",[("""            #[path = "../../〰️add-edge-load/🦀️.rs"]
            pub mod add_edge_load;
""","""            #[path = "../../〰️add-edge-load/🦀️.rs"]
            pub mod add_edge_load;
            #[path = "../../🧱️add-edge-support/🦀️.rs"]
            pub mod add_edge_support;
""")])
edit(E+"🦀️.rs",[
("use semio_s_artifact_fem_2d_editor_commands::editor::fem2d::commands::add_edge_load;\n","use semio_s_artifact_fem_2d_editor_commands::editor::fem2d::commands::add_edge_load;\nuse semio_s_artifact_fem_2d_editor_commands::editor::fem2d::commands::add_edge_support;\n"),
('        "addPrescribedDisplacement" as "add-prescribed-displacement" => add_prescribed_displacement::AddPrescribedDisplacement,\n','        "addPrescribedDisplacement" as "add-prescribed-displacement" => add_prescribed_displacement::AddPrescribedDisplacement,\n        "addEdgeSupport" as "add-edge-support" => add_edge_support::AddEdgeSupport,\n'),
])
R=E+"🧾️retained-command-contracts-and-work/🦀️.rs"
edit(R,[
('    "addPrescribedDisplacement",\n];\n\npub(super) const FEM2D_RETAINED_PAYLOAD_SCHEMA','    "addPrescribedDisplacement",\n    "addEdgeSupport",\n];\n\npub(super) const FEM2D_RETAINED_PAYLOAD_SCHEMA'),
('    ArtifactToolPublicationContract { tool_id: "addPrescribedDisplacement", lanes: &[ArtifactToolPublicationLane::Artifact] },\n','    ArtifactToolPublicationContract { tool_id: "addPrescribedDisplacement", lanes: &[ArtifactToolPublicationLane::Artifact] },\n    ArtifactToolPublicationContract { tool_id: "addEdgeSupport", lanes: &[ArtifactToolPublicationLane::Artifact] },\n'),
('    "addPrescribedDisplacement",\n];\n\n/// 🎯️ The declared contract of one fem2d tool','    "addPrescribedDisplacement",\n    "addEdgeSupport",\n];\n\n/// 🎯️ The declared contract of one fem2d tool'),
])
P=E+"🎛️play-app-editor/🦀️.rs"
edit(P,[
('            "addEdgeLoad" => fem2d_tool_contract("addEdgeLoad"),\n','            "addEdgeLoad" => fem2d_tool_contract("addEdgeLoad"),\n            "addEdgeSupport" => fem2d_tool_contract("addEdgeSupport"),\n'),
('            "addEdgeLoad" => Ok(Fem2dCommand::AddEdgeLoad(','            "addEdgeSupport" => Ok(Fem2dCommand::AddEdgeSupport(add_edge_support::AddEdgeSupport { region_id: text("regionId").filter(|id| !id.is_empty()), edge: number("edge").map(|edge| edge as u32), start_node_id: text("startNodeId").filter(|id| !id.is_empty()), end_node_id: text("endNodeId").filter(|id| !id.is_empty()), fixed: fem2d_dofs(text("fixed").as_deref()), spring_tx: number("springTx"), spring_ty: number("springTy") })),\n            "addEdgeLoad" => Ok(Fem2dCommand::AddEdgeLoad('),
])
U=E+"🚀️ui-helpers-and-app-assembly/🦀️.rs"
edit(U,[
('            .app_command("addEdgeLoad", LocalizedLabel::native("Add Edge Load"','''            .app_command("addEdgeSupport", LocalizedLabel::native("Add Edge Support", "Linienlager hinzufügen"), "document", semio_plugin::ActionKind::Mutation)
            .command_args("addEdgeSupport", vec![
                ActionArgDef::text("regionId", LocalizedLabel::native("Region", "Bereich")),
                ActionArgDef::number("edge", LocalizedLabel::native("Edge", "Kante")),
                ActionArgDef::text("startNodeId", LocalizedLabel::native("Start Node", "Startknoten")),
                ActionArgDef::text("endNodeId", LocalizedLabel::native("End Node", "Endknoten")),
                ActionArgDef::text("fixed", LocalizedLabel::native("Fixed Degrees of Freedom", "Gesperrte Freiheitsgrade")).default_value(&"tx,ty"),
                ActionArgDef::number("springTx", LocalizedLabel::native("Spring kx (N/m per m)", "Feder kx (N/m pro m)")),
                ActionArgDef::number("springTy", LocalizedLabel::native("Spring ky (N/m per m)", "Feder ky (N/m pro m)")),
            ])
            .app_command("addEdgeLoad", LocalizedLabel::native("Add Edge Load"'''),
('            .action_interactive_job("addEdgeLoad", InteractiveJobClassification::Migrated)\n','            .action_interactive_job("addEdgeLoad", InteractiveJobClassification::Migrated)\n            .action_interactive_job("addEdgeSupport", InteractiveJobClassification::Migrated)\n'),
('            .action_describe("addEdgeLoad", ','            .action_describe("addEdgeSupport", LocalizedLabel::native("Adds a support spread over every mesh node of a region boundary edge, or of the segment between two document nodes: it restrains the given translations (tx, ty), and an optional spring stiffness per length is lumped consistently along the edge.", "Fügt ein Lager hinzu, das auf jeden Netzknoten einer Randkante eines Bereichs oder der Strecke zwischen zwei Dokumentknoten wirkt: es sperrt die angegebenen Verschiebungen (tx, ty), und eine optionale Federsteifigkeit pro Länge wird konsistent entlang der Kante verteilt."))\n            .action_describe("addEdgeLoad", '),
])
edit(E+"🧪️tests/🔬️app-2/🦀️.rs",[('#[path = "../../🎮️commands/〰️add-edge-load/🧪️tests/🔬️unit/🦀️.rs"]\nmod add_edge_load;\n','#[path = "../../🎮️commands/〰️add-edge-load/🧪️tests/🔬️unit/🦀️.rs"]\nmod add_edge_load;\n#[path = "../../🎮️commands/🧱️add-edge-support/🧪️tests/🔬️unit/🦀️.rs"]\nmod add_edge_support;\n')])
edit(E+"🧪️tests/🧫️fixtures/⚖️declared-verb-examples/🔣️.json",[('    "addEdgeLoad": {','    "addEdgeSupport": { "regionId": "r1", "edge": 3, "fixed": "tx", "springTy": 500 },\n    "addEdgeLoad": {')])
