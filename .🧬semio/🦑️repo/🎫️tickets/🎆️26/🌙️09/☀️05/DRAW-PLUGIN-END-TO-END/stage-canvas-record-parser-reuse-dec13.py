from hashlib import sha256
import json
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

ticket=Path(__file__).parent
generated=ticket/"🗑️generated"
name="wgpu-canvas-reuse-record-parser-dec13"
parent=generated/"wgpu-canvas-immutable-record-sequence-dec13.zip"
assert sha256(parent.read_bytes()).hexdigest()=="1c341408a5d713fe22ea36173d967a63fe3b02f82f308b443b3571db8ccfc3eb"
with ZipFile(parent) as z:
    index=json.loads(z.read("stage.json"))
    grammar,sequence=[next(p for p in index["bases"] if p.endswith(suffix)) for suffix in (
        "🧮️canvas-record-grammar/🦀️.rs","📚️canvas-record-sequence/🦀️.rs")]
    paths=[grammar,sequence]
    original={p:z.read("tree/"+p) for p in paths}

def replace(text, old, new):
    assert text.count(old)==1,(old,text.count(old))
    return text.replace(old,new,1)

parser="🧰️framework/🔨️modules/🎒️pack/🔤️json/🧮️parser-and-grammar-cursor/🦀️.rs"
parser_hash="126f9b60c5e52779afc4d8a786589fcb310d1a43d0965a6d1ebb78bd1a085e4d"
parser_source=Path(parser).read_bytes()
assert sha256(parser_source).hexdigest()==parser_hash
anchor="    /// 🧮️ Bounds one normal turn's copied bytes"
parser_code=replace(parser_source.decode(),anchor,(ticket/"json-restart-completed-dec13.rs").read_text()+"\n"+anchor)

anchor="    pub fn take_value("
bridge=replace(original[grammar].decode(),anchor,(ticket/"canvas-record-grammar-restart-dec13.rs").read_text()+"\n"+anchor)

stream=replace(original[sequence].decode(),"Parse, Offer, RetireParser, Complete","Parse, Offer, Complete")
stream=replace(stream,'''                    let Some((grammar, progress)) = CanvasBorrowedRecordGrammar::begin(span, effect)? else { return Ok(pending()); };
                    self.grammar = Some(grammar);''','''                    let progress = if let Some(grammar) = self.grammar.as_mut() {
                        let Some(progress) = grammar.restart(span, effect)? else { return Ok(pending()); };
                        progress
                    } else {
                        let Some((grammar, progress)) = CanvasBorrowedRecordGrammar::begin(span, effect)? else { return Ok(pending()); };
                        self.grammar = Some(grammar);
                        progress
                    };''')
stream=replace(stream,"self.phase = Phase::RetireParser;","self.phase = Phase::Scan;")
stream=replace(stream,'''            Phase::RetireParser => {
                let poll = self.retire_grammar(effect)?;
                if self.grammar.is_none() { self.phase = Phase::Scan; }
                Ok(poll)
            }
''','')

sources={grammar:bridge,sequence:stream,parser:parser_code}
bases={p:index["bases"][p] for p in paths}
bases[parser]=parser_hash
stage=dict(version=1,id=name,lane="agent",title="Reuse the Completed Canvas Record Grammar",bases=bases,
    dependencies={p:dict(stage=parent.stem,sha256=sha256(original[p]).hexdigest()) for p in paths})
entries={"stage.json":json.dumps(stage,ensure_ascii=False,sort_keys=True).encode(),
         **{"tree/"+p:data.encode() for p,data in sources.items()}}
destination=generated/(name+".zip")
with ZipFile(destination,"w") as z:
    for key,value in sorted(entries.items()):
        z.writestr(ZipInfo(key),value,compress_type=ZIP_DEFLATED)
with ZipFile(destination) as z:
    assert z.testzip() is None
(generated/(name+"-scope.json")).write_text(json.dumps(dict(snapshot="1797043018788-000000-g1-server",paths=list(bases)),ensure_ascii=False))
print(sha256(destination.read_bytes()).hexdigest())
