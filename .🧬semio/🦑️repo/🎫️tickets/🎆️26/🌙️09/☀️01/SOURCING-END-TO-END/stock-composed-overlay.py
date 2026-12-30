from pathlib import Path
import contextlib,hashlib,io,runpy,sys
HERE=Path(__file__).resolve().parent
ROOT=HERE.parents[6]
if sys.argv[1:]: raise SystemExit("read-only overlay: source writes are disabled")
def stage(name):
    prior=sys.argv;sys.argv=[str(HERE/name)]
    try:
        with contextlib.redirect_stdout(io.StringIO()):return runpy.run_path(str(HERE/name))
    finally:sys.argv=prior
def one(text,old,new):
    if text.count(old)!=1:raise SystemExit("overlay anchor mismatch: "+old[:100])
    return text.replace(old,new,1)
def add(mapping,path,text):
    path=Path(path)
    if path in mapping:raise SystemExit("unresolved overlay collision: "+str(path))
    if len(str((ROOT/path).resolve()))>256:raise SystemExit("path exceeds limit: "+str(path))
    mapping[path]=text
source=stage("stock-paged-utf8-stage.py");receipt=stage("stock-natural-receipt-stage.py")
current=stage("stock-captured-currentness-stage.py");fresh=stage("stock-fresh-retirement-stage.py")
route=stage("stock-natural-action-stage.py");route_law=stage("stock-natural-action-integration-stage.py")
rows=stage("stock-recorded-row-stage.py");pair=stage("stock-pair-return-handoff-stage.py")
worker=stage("stock-import-worker-stage.py");pages=stage("stock-pair-pages-stage.py")
bridge=stage("stock-text-source-bridge-stage.py")
overlay={}
read=(ROOT/source["SOURCE"]).read_text()
read=one(read,source["anchor"],source["replacement"])
read=one(read,"    pub fn advance(&mut self,output:&mut[u8],cx:&mut StepContext<'_>)->Result<Option<usize>,OriginalTurnFailure>{",receipt["port"]+"\n    pub fn advance(&mut self,output:&mut[u8],cx:&mut StepContext<'_>)->Result<Option<usize>,OriginalTurnFailure>{")
add(overlay,source["SOURCE"],read)
add(overlay,receipt["test"],receipt["test"].read_text()+"\n"+receipt["law"])
fixture=Path(receipt["test"]).with_name("stock-natural-receipt.json")
if (ROOT/fixture).exists():raise SystemExit("existing native receipt fixture requires review")
add(overlay,fixture,(HERE/"stock-natural-receipt.json").read_text())
add(overlay,current["SOURCE"],current["new_source"]);add(overlay,current["TEST"],current["new_test"])
add(overlay,fresh["PROTOCOL"],fresh["new_source"]);add(overlay,fresh["TEST"],fresh["new_tests"])
add(overlay,route["EDITOR"],route["new_editor"]);add(overlay,route["TRAIT"],route["new_trait"])
add(overlay,route_law["FIXTURE"],route_law["new_fixture"]);add(overlay,route_law["LAWS"],route_law["new_laws"])
row_source=one(rows["new_source"],pair["anchor"],pair["addition"]+pair["anchor"])
row_test=one(rows["new_test"],pair["old"],pair["new"])
add(overlay,rows["SOURCE"],row_source);add(overlay,rows["TEST"],row_test)
app=(ROOT/worker["APP"]).read_text();app=one(app,"use super::*;","use super::*;\n#[path=\"stock-import-work.rs\"] mod stock_import_work;\n#[path=\"stock-pair-pages.rs\"] mod stock_pair_pages;")
if 'action:"importStockCsv"' in app or 'ORIGINAL_PAGED_FILE_ACTIONS:&' in app:raise SystemExit("unready Stock action is registered")
add(overlay,worker["APP"],app)
missing_join=r'''
#[cfg(test)]
mod composed_missing_source_law {
    use super::*;
    #[test]
    fn decoded_original_text_must_become_a_paid_row_source() {
        fn bind_exact(reader:&StockPagedUtf8<SOURCE_MAX>,packet:&mut semio_s_artifact_sourcing_curation_transfer::import_cursor::StockCsvHeaderPacket,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>) {
            let decoded = reader.text.original().expect("decoded UTF-8");
            let _ = packet.bind(decoded,effect);
        }
        let _ = bind_exact;
    }
}
'''
add(overlay,worker["TARGET"],worker["new_worker"]+missing_join)
add(overlay,pages["TARGET"],pages["code"]+pages["law"])
for path,text in sorted(overlay.items(),key=lambda item:str(item[0])):
 print(hashlib.sha256(text.encode()).hexdigest()[:12],len(text.encode()),path)
print("overlay:",len(overlay),"in-memory files; no files written")
print("expected native test type refusal: decoded &str lacks RetainedCloneRef<String>; String Source admission/loan/unique close is not yet joined")
print("bridge candidate inspected; not mounted because its retained decoder/loan driver is not connected to the worker")
