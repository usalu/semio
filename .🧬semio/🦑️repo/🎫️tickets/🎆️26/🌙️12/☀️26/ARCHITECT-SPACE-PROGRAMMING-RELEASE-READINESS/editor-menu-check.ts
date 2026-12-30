import assert from "node:assert/strict";
const { editorMenuKey, editorMenuAnchor } = await import(process.cwd()+"/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/⌨️editor-input/menu.ts");
for(const press of [{key:"ContextMenu"},{key:"F10",shiftKey:true}]) assert.equal(editorMenuKey(press),true);
for(const press of [{key:"F10"},{key:"F10",shiftKey:true,altKey:true},{key:"ContextMenu",ctrlKey:true},{key:"ContextMenu",metaKey:true},{key:"ContextMenu",isComposing:true},{key:"ContextMenu",defaultPrevented:true},{key:"ContextMenu",repeat:true}]) assert.equal(editorMenuKey(press),false);
assert.deepEqual(editorMenuAnchor({getBoundingClientRect:()=>({left:10,top:20,width:100,height:60})}),{x:60,y:50});
console.log("editor menu chord and anchor passed");
