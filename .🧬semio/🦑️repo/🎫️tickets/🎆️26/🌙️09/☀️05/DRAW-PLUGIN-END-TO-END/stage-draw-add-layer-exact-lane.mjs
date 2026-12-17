/** 🛂️ Keeps Draw's Add Layer publication distinct from the original media operation. */
import assert from "node:assert/strict";
const edits=[
  [
    "✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧾️bounded-commands/🦀️.rs",
    "const DRAWING_ADD_LAYER_PUBLICATION_CONTRACTS: &[semio_plugin::ArtifactToolPublicationContract] = &[semio_plugin::ArtifactToolPublicationContract { tool_id: \"addLayer\", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::Interaction] }];",
    "const DRAWING_ADD_LAYER_PUBLICATION_CONTRACTS: &[semio_plugin::ArtifactToolPublicationContract] = &[semio_plugin::ArtifactToolPublicationContract { tool_id: \"addLayer\", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact] }];"
  ],
  [
    "✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/⌨️command-laws/🦀️.rs",
    "    assert_eq!(image_add.lanes, &[semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::Interaction], \"image publication emits both drawing mutations and its atomic selection\");",
    "    assert_eq!(image_add.lanes, &[semio_plugin::ArtifactToolPublicationLane::Artifact], \"Add Layer requests the picker while its separate importer owns selection publication\");"
  ]
];
const staged=[];
for(const [path,before,after] of edits){
 const current=await Bun.file(path).text();
 assert.equal(current.split(before).length,2,"Expected one exact source anchor in "+path);
 staged.push({path,current,next:current.replace(before,after)});
}
if(Bun.argv.includes("--apply")){
 for(const {path,current,next} of staged){
  assert.equal(await Bun.file(path).text(),current,"Source changed before commit: "+path);
  await Bun.write(path,next);
 }
}
console.log((Bun.argv.includes("--apply")?"Applied":"Validated")+" the two exact Draw Add Layer lane edits.");