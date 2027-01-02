"""🚰️ Stage a bounded natural-stream close in the mounted decoder and publisher."""
from pathlib import Path
import difflib

ticket = Path(__file__).parent
host = Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🗂️natural-file-and-media-artifacts/🦀️.rs")
publish = Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/📥️natural-file/🦀️.rs")
host_before = host.read_text()
publish_before = publish.read_text()

def edit(text, old, new):
    assert text.count(old) == 1, old
    return text.replace(old, new)

updated = edit(host_before,
    "use semio_framework_value::{DslValue, RetirementDemand, ValueError};",
    "use semio_framework_value::{DslValue, OriginalRetirementPoll, RetainedAllocationEffect, RetainedCloneStep, RetirementDemand, ValueError, retained_clone::retained_clone_grant_admits};")
updated = edit(updated,
    "    fn begin_close(&mut self);\n    fn close_step",
    """    /// 🚪️ Settles format-specific scratch before the host may publish a completed decode.
    fn finish_before_publication(&mut self, _context: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        Ok(true)
    }

    fn begin_close(&mut self);
    fn close_step""")
updated = edit(updated,
    """    fn finish(&mut self) -> Result<Option<T>, MediaError>;
    /// 📐️ Hears""",
    """    fn finish(&mut self) -> Result<Option<T>, MediaError>;
    /// 🛑️ Seals the stream after one result, refusal, or cancellation.
    fn begin_close(&mut self) {}
    /// 📏️ Quotes the stream’s next original retirement action.
    fn close_demands(&self, _body:usize) -> Result<RetirementDemand,ValueError> { Ok(Default::default()) }
    /// ♻️ Releases one funded unit of format-owned parser scratch.
    fn close_step(&mut self, _body:usize, _effect:&mut RetainedAllocationEffect<'_>) -> OriginalRetirementPoll {
        natural_file_retirement::settled(Ok(RetainedCloneStep::Complete(Default::default())),0)
    }
    /// 🏁️ Reports that no format-owned scratch requires further close turns.
    fn terminal_is_empty(&self) -> bool { true }
    /// 📐️ Hears""")
updated=edit(updated,"/// 🚰️ Controlled decoder that feeds","const NATURAL_STREAM_CLOSE_BODY:usize=65_536;\n\n/// 🚰️ Controlled decoder that feeds")

start=updated.index("struct StreamedNaturalDecodeCursor")
end=updated.index("/// 🚰️ Builds the streamed decoder",start)
chunk=updated[start:end]
chunk=edit(chunk,"    closing: bool,","    completed: bool,\n    closing: bool,")
chunk=edit(chunk,"as usize, closing: false }","as usize, completed: false, closing: false }")
chunk=edit(chunk,"decoded_items: usize::from(self.stream.is_none())","decoded_items: usize::from(self.completed)")
chunk=edit(chunk,
"""    fn progress(&self) -> NaturalFileDecodeProgress {
        NaturalFileDecodeProgress { consumed_input_bytes: self.offset, decoded_items: usize::from(self.completed), owned_output_bytes: 0, completed_work_units: self.offset as u64 + self.steps }
    }
}""",
"""    fn progress(&self) -> NaturalFileDecodeProgress {
        NaturalFileDecodeProgress { consumed_input_bytes: self.offset, decoded_items: usize::from(self.completed), owned_output_bytes: 0, completed_work_units: self.offset as u64 + self.steps }
    }

    fn stream_retirement_demand(&self) -> Result<RetirementDemand,ValueError> {
        let Some(stream) = self.stream.as_ref() else { return Ok(Default::default()); };
        if stream.terminal_is_empty() {
            Ok(RetirementDemand { release_bytes: std::mem::size_of_val(&**stream), depth:1, ..Default::default() })
        } else {
            stream.close_demands(NATURAL_STREAM_CLOSE_BODY)
        }
    }

    fn close_stream(&mut self, effect:&mut RetainedAllocationEffect<'_>) -> OriginalRetirementPoll {
        use natural_file_retirement::settled;
        let grant = effect.grant();
        let demand = match self.stream_retirement_demand() { Ok(demand) => demand, Err(error) => return settled(Err(error),0) };
        let Some(stream) = self.stream.as_mut() else { return settled(Ok(RetainedCloneStep::Complete(Default::default())),0); };
        if grant.maximum_items == 0 || !retained_clone_grant_admits(grant,demand) {
            return settled(Ok(RetainedCloneStep::Progress(Default::default())),0);
        }
        if !stream.terminal_is_empty() { return stream.close_step(NATURAL_STREAM_CLOSE_BODY,effect); }
        match effect.performed(1) {
            Ok(true) => {
                self.stream = None;
                settled(Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,released_bytes:demand.release_bytes,..Default::default()})),1)
            }
            Ok(false) => settled(Ok(RetainedCloneStep::Progress(Default::default())),0),
            Err(error) => settled(Err(error),0),
        }
    }
}""")
chunk=edit(chunk,
"""                    self.notice = stream.take_notice();
                    return Err(error.into());""",
"""                    self.notice = stream.take_notice();
                    self.begin_close();
                    return Err(error.into());""")
chunk=edit(chunk,
"""            if let Some(snapshot) = finished? {
                self.stream = None;
                return Ok(NaturalFileDecodeStep::Complete { snapshot, progress: self.progress() });
            }""",
"""            match finished {
                Ok(Some(snapshot)) => {
                    self.completed = true;
                    self.begin_close();
                    return Ok(NaturalFileDecodeStep::Complete { snapshot, progress: self.progress() });
                }
                Ok(None) => {}
                Err(error) => {
                    self.begin_close();
                    return Err(error.into());
                }
            }""")

chunk=edit(chunk,
"""    fn begin_close(&mut self) {
        self.closing = true;
    }

    fn close_step""",
"""    fn begin_close(&mut self) {
        if self.closing { return; }
        self.closing = true;
        if let Some(stream) = self.stream.as_mut() { stream.begin_close(); }
    }

    fn finish_before_publication(&mut self, context:&mut semio_framework_job::StepContext<'_>) -> Result<bool,semio_framework_job::OriginalTurnFailure> {
        if self.stream.is_none() { return Ok(true); }
        context.set_stage("natural-file-import-retire-parser");
        self.close_original_step(context)?;
        Ok(self.stream.is_none())
    }

    fn original_close_demand(&self) -> Option<RetirementDemand> {
        self.stream.as_ref().map(|_|self.stream_retirement_demand().unwrap_or_default())
    }

    fn close_original_step(&mut self, context:&mut semio_framework_job::StepContext<'_>) -> Result<semio_framework_job::InteractiveJobCloseStep,semio_framework_job::OriginalTurnFailure> {
        self.begin_close();
        let demand = self.stream_retirement_demand()?;
        semio_framework_job::close_original_effect_step(context,demand,|effect|self.close_stream(effect))
    }

    fn close_step""")
chunk=edit(chunk,
"""        self.stream = None;
        if let Some(source) = self.paged.as_mut()""",
"""        if self.stream.is_some() {
            let step=store::os_store::snapshot_read::settle_close_poll(self.close_stream(effect))?;
            return Ok(PluginLifecycleStep::Progress(step.progress()));
        }
        if let Some(source) = self.paged.as_mut()""")
chunk=edit(chunk,
"""        if let Some(source) = self.paged.as_ref() { return source.next_demand(body); }""",
"""        if self.stream.is_some() { return self.stream_retirement_demand(); }
        if let Some(source) = self.paged.as_ref() { return source.next_demand(body); }""")
updated=updated[:start]+chunk+updated[end:]

publication = edit(publish_before,
"""    fn take_decoder_notice(&mut self) -> Option<NaturalFileNotice>""",
"""    fn finish_decoder_before_publication(&mut self, cx:&mut semio_framework_job::StepContext<'_>) -> Result<bool,semio_framework_job::OriginalTurnFailure> {
        match (self.action_decoder.as_mut(), self.decoder.as_mut()) {
            (Some(NaturalFileDecodeOwner::Controlled(owner)), _) => owner.finish_before_publication(cx),
            (None, Some(NaturalFileDecodeOwner::Controlled(owner))) => owner.finish_before_publication(cx),
            _ => Ok(true),
        }
    }

    fn take_decoder_notice(&mut self) -> Option<NaturalFileNotice>""")
for stage in ("Encode","Publish"):
    old = "            NaturalFileImportStage::" + stage + " => {\n"
    publication = edit(publication,old,old+"                if !self.finish_decoder_before_publication(cx)? { return Ok(None); }\n")


test = host.parent / "🧪️tests" / "🔬️streamed-decode" / "🦀️.rs"
fixture = host.parent / "🧫️fixtures" / "🚰️streamed-decode" / "close.json"
test_before = test.read_text()
test_after = test_before + r'''
struct ClosingStream {
    mode:String,
    scratch:Option<Vec<u8>>,
    trace:Arc<std::sync::Mutex<Vec<&'static str>>>,
    closing:bool,
}

impl ClosingStream {
    fn mark(&self, event:&'static str){self.trace.lock().unwrap().push(event);}
}

impl Drop for ClosingStream {
    fn drop(&mut self){self.mark("drop");}
}

impl NaturalFileStream<usize> for ClosingStream {
    fn push(&mut self,chunk:&[u8])->Result<(),MediaError>{
        assert!(!self.closing);
        self.mark("push");
        self.scratch=Some(chunk.to_vec());
        if self.mode=="push-refusal"{return Err(MediaError::Payload("test".into(),"push refusal".into()));}
        Ok(())
    }
    fn finish(&mut self)->Result<Option<usize>,MediaError>{
        assert!(!self.closing);
        self.mark("finish");
        if self.mode=="finish-refusal"{return Err(MediaError::Payload("test".into(),"finish refusal".into()));}
        Ok(Some(self.scratch.as_ref().unwrap().len()))
    }
    fn take_notice(&mut self)->Option<NaturalFileNotice>{self.mark("notice");None}
    fn begin_close(&mut self){assert!(!self.closing);self.closing=true;self.mark("begin-close");}
    fn close_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{
        assert_eq!(body,NATURAL_STREAM_CLOSE_BODY);
        Ok(RetirementDemand{release_bytes:self.scratch.as_ref().map_or(0,Vec::capacity),depth:1,..Default::default()})
    }
    fn close_step(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>)->OriginalRetirementPoll{
        assert!(self.closing);
        let release_bytes=self.close_demands(body).unwrap().release_bytes;
        assert!(effect.grant().maximum_release_bytes>=release_bytes);
        assert!(effect.performed(1).unwrap());
        self.mark("retire");
        self.scratch=None;
        natural_file_retirement::settled(Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,released_bytes:release_bytes,..Default::default()})),1)
    }
    fn terminal_is_empty(&self)->bool{self.closing&&self.scratch.is_none()}
}

#[test]
fn streamed_parser_closes_once_before_publication_or_after_refusal() {
    let law:serde_json::Value=serde_json::from_str(include_str!("../../🧫️fixtures/🚰️streamed-decode/close.json")).unwrap();
    let input=law["input"].as_u64().unwrap() as usize;
    for row in law["cases"].as_array().unwrap(){
        let mode=row["mode"].as_str().unwrap();
        let trace=Arc::new(std::sync::Mutex::new(Vec::new()));
        let mut caller=caller();
        let mut decoder=StreamedNaturalDecodeCursor::new(
            Some(vec![7;input]),None,input,semio_framework::ToolExecutionContract::resumable(1,8_192,input as u64,1<<25,7_500,1,1),
            Box::new(ClosingStream{mode:mode.into(),scratch:None,trace:trace.clone(),closing:false}),
        );
        let mut snapshot=None;
        let mut refused=false;
        caller.turn(grant(),|cx|cx.with_original_work_loan(64,u64::MAX,|cx|{
            match decoder.advance(cx){
                Ok(NaturalFileDecodeStep::Complete{snapshot:value,progress})=>{snapshot=Some(value);assert_eq!(progress.decoded_items,1);}
                Err(_)=>refused=true,
                _=>panic!("file did not reach a decisive step"),
            }
            Ok::<(),OriginalTurnFailure>(())
        })).unwrap();
        assert_eq!(refused,mode!="success");
        assert_eq!(snapshot,(mode=="success").then_some(input));
        assert!(decoder.stream.is_some());
        assert_eq!(decoder.retirement_demands(0).unwrap().release_bytes,input);
        assert_eq!(decoder.retirement_demands(1024).unwrap().release_bytes,input);

        let denied=RetainedCloneGrant{maximum_release_bytes:0,..grant()};
        let before=trace.lock().unwrap().clone();
        caller.turn(denied,|cx|cx.with_original_work_loan(64,u64::MAX,|cx|{
            if refused{decoder.close_original_step(cx)?;}else{assert!(!decoder.finish_before_publication(cx)?);}
            Ok::<(),OriginalTurnFailure>(())
        })).unwrap();
        assert!(decoder.stream.is_some());
        assert_eq!(*trace.lock().unwrap(),before);

        for _ in 0..8 {
            if decoder.stream.is_none(){break;}
            caller.turn(grant(),|cx|cx.with_original_work_loan(64,u64::MAX,|cx|{
                if refused{decoder.close_original_step(cx)?;}else{decoder.finish_before_publication(cx)?;}
                Ok::<(),OriginalTurnFailure>(())
            })).unwrap();
        }
        assert!(decoder.stream.is_none());
        let expected:Vec<&str>=row["events"].as_array().unwrap().iter().map(|event|event.as_str().unwrap()).collect();
        assert_eq!(*trace.lock().unwrap(),expected);
        caller.retire(grant());
    }
}
'''
fixture_after = """{
  "input": 32,
  "cases": [
    {"mode":"success","events":["push","finish","notice","begin-close","retire","drop"]},
    {"mode":"push-refusal","events":["push","notice","begin-close","retire","drop"]},
    {"mode":"finish-refusal","events":["push","finish","notice","begin-close","retire","drop"]}
  ]
}
"""
def patch(path, before, after):
    start="/dev/null" if not before else "a/"+str(path)
    return "".join(difflib.unified_diff(before.splitlines(True),after.splitlines(True),fromfile=start,tofile="b/"+str(path)))

out=ticket/"draw-natural-stream-close-staged.patch"
out.write_text(patch(host,host_before,updated)+patch(publish,publish_before,publication)+patch(test,test_before,test_after)+patch(fixture,"",fixture_after))
for name,text in (("draw-natural-stream-host.rs",updated),("draw-natural-stream-publish.rs",publication),("draw-natural-stream-close-test.rs",test_after),("draw-natural-stream-close-fixture.json",fixture_after)):
    (ticket/"🗑️generated"/name).write_text(text)
print(out)
