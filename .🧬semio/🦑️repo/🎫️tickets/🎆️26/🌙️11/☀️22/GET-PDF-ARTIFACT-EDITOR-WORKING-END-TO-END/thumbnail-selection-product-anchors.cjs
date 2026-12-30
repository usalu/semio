const fs=require("node:fs"),assert=require("node:assert/strict");
const editor="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/",plugin="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/";
const checks=[
 [editor+"🖼️page/🔭️view/🖼️thumbnails/🦀️.rs",'("domainId", object_domain), ("targets", targets.as_str()), ("merge", "invertive")'],
 [editor+"🖼️page/🔭️view/🖼️thumbnails/🦀️.rs",'UiText::try_from_str(value)'],
 [editor+"🖼️page/🎬️actions/🦀️.rs",'let paper = format!("p{page}:paper");'],
 [editor+"🖼️page/🎬️actions/🦀️.rs",'window.interactions = vec![semio_plugin::InteractionRef::new(OBJECT_DOMAIN)];'],
 [editor+"🫧️transient/🧵️work/🦀️.rs",'interaction.selection(page::OBJECT_DOMAIN).ids.as_slice()'],
 [editor+"📥️local-image/🦀️.rs",'PageAuthoringWork::<App>::new'],
 [editor+"🖼️page/✍️authoring/🦀️.rs",'fn step(&mut self, input: &ArtifactCommandInputs'],
 [plugin+"🧵️retained-command/🔖️checkpoint-and-work-contract/🦀️.rs","pub interaction: &'a protocol::InteractionState"],
 [plugin+"🧵️instance/🖼️render/📥️staging/🧭️interaction/🦀️.rs",'let validated = protocol::validate_state(&outlines, &topology, &combined).await;'],
 [plugin+"📜️declaration/👷️job/🎯️completion-and-owned-context/🦀️.rs",'pub canonical_base_revision: [u8; 32]'],
];
for(const [file,needle] of checks)assert.ok(fs.readFileSync(file,"utf8").includes(needle),file+" anchor missing");
console.log(JSON.stringify({anchors:checks.length,status:"present",writes:false}));
