
const g = ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END/🗑️generated/";
const stage="bim-paid-void-census-opening-borrow-1702-delta";
const specs=[
["bim-paid-void-classification-census-1652-delta","841aebad8c9fb36309492edbc762b0e7244c0c3c7b42eb13ff334b2bd3b527dd"],
["house-paid-area-scheme-authoring-writer-1637-delta","a4fc4a6e6790dbcc2ffbb5eff24bf7e82d8a58c243496d6990175b972283a69a"],
["bim-editor-hosted-opening-run-1632-delta","989d65b467de07dc17582ddaeb1763431622ec84857d454bec35fa0daa29b8f7"]];
const rows=[];
for(let i=0;i<specs.length;i++){
 const [parent,hash]=specs[i];let updates=await Bun.file(g+parent+"/updates.json").json();let row=updates.find(x=>x[3]===hash);if(!row)throw Error("path");
 let s=await Bun.file(g+parent+"/objects/"+hash).text();
 if(i===0){
 const mark="#[derive(Clone, Copy, semio_framework_value::RetireOwned)]\npub(super) struct IfcClassificationVoidHolderReceipt";
 const trait=`/// 🕳️ Borrows a retained completed authored void by source ordinal.
pub trait IfcClassificationVoidSource<T: ?Sized> {
    fn classification_void_step<'a>(&'a self, read: &SnapshotRead<T>, ordinal: usize, cx: &mut StepContext<'_>) -> Result<Option<&'a super::IfcCompletedVoid>, InferenceWorkFailure>;
}

`;
 if(!s.includes(mark))throw Error("marker");s=s.replace(mark,trait+mark);
 s=s.replace("    receipt_count: usize,\n","");
 s=s.replace("    index: usize,\n    byte: usize,\n    found: Option<IfcClassificationVoidHolderReceipt>,","    byte: usize,\n    found: Option<IfcClassificationVoidHolderReceipt>,");
 s=s.replaceAll("A: IfcClassificationAssignmentSource<T>>(\n", "A: IfcClassificationAssignmentSource<T>>(\n");
 const at=s.indexOf("pub(super) struct IfcVoidHolderCensus");let lead=s.slice(0,at), tail=s.slice(at);
 tail=tail.replaceAll("A: IfcClassificationAssignmentSource<T>>(", "A: IfcClassificationAssignmentSource<T>, V: IfcClassificationVoidSource<T>>(");
 tail=tail.replaceAll("receipts: &[super::IfcCompletedVoid]", "receipts: &V");
 tail=tail.replace("receipts: receipts.as_ptr() as usize,\n            receipt_count: receipts.len(), extent, ordinal: 0, index: 0, byte: 0", "receipts: receipts as *const V as usize,\n            extent, ordinal: 0, byte: 0");
 tail=tail.replace("self.receipts != receipts.as_ptr() as usize\n            || self.receipt_count != receipts.len()", "self.receipts != receipts as *const V as usize");
 tail=tail.replace('            if self.index != receipts.len() { return Err(ValueError::invariant("classification extra void receipt").into()); }\n',"");
 tail=tail.replace('let receipt = receipts.get(self.index).ok_or_else(|| ValueError::invariant("classification void receipt missing"))?;', 'let Some(receipt) = receipts.classification_void_step(read, self.ordinal, cx)? else { return Ok(None) };');
 tail=tail.replaceAll("self.index += 1; ","");
 s=lead+tail;
 if(tail.includes("receipts.as_ptr()")||tail.includes("self.index")||tail.includes("receipt_count"))throw Error("incomplete census replacement");
 } else if(i===1){
 let mark="pub use classification_reference::{IfcClassificationAssignment,";
 if(!s.includes(mark))throw Error("barrel");s=s.replace(mark,"pub use classification_reference::{IfcClassificationVoidSource, IfcClassificationAssignment,");
 }else{
 const add=`
/// 🕳️ Borrows completed void receipts from the original ordered opening carrier.
pub struct OriginalIfcClassificationVoids<'a> {
    pub run: &'a OriginalIfcOpeningRun,
    pub staged: &'a StagedExport,
}
impl semio_s_artifact_bim_model_examples::standards::v1::subsets::any::io::export::ifc::writer::IfcClassificationVoidSource<super::ModelSnapshot> for OriginalIfcClassificationVoids<'_> {
    fn classification_void_step<'a>(&'a self, read: &IfcSnapshotRead, ordinal: usize, cx: &mut StepContext<'_>) -> Result<Option<&'a IfcCompletedVoid>, InferenceWorkFailure> {
        self.run.check(read, cx)?;
        if self.run.closing || self.run.checkpoint.is_none() || self.run.rows.len() != self.run.extent {
            return Err(ValueError::invariant("classification opening carrier incomplete").into());
        }
        if !cx.charge_work_unit() { return Ok(None); }
        let history = self.staged.original_carrier.as_ref().and_then(|v| v.completed_openings.as_ref())
            .ok_or_else(|| ValueError::invariant("classification opening history missing"))?;
        if history.len().checked_add(1) != Some(self.run.extent) || ordinal == 0 {
            return Err(ValueError::invariant("classification opening history extent changed").into());
        }
        let row = history.get(ordinal - 1).ok_or_else(|| ValueError::invariant("classification void ordinal missing"))?;
        match row {
            CompletedOpening::Void(receipt, _) if receipt.opening_index() == ordinal => Ok(Some(receipt)),
            _ => Err(ValueError::invariant("classification void receipt missing").into()),
        }
    }
}
`;
 s+=add;
 }
 let output=new Bun.CryptoHasher("sha256").update(s).digest("hex");await Bun.write(g+stage+"/objects/"+output,s);
 rows.push([row[0],row[1],hash,output]);
}
let text=JSON.stringify(rows);await Bun.write(g+stage+"/updates.json",text);
console.log("manifest",new Bun.CryptoHasher("sha256").update(text).digest("hex"));console.log(JSON.stringify(rows));
