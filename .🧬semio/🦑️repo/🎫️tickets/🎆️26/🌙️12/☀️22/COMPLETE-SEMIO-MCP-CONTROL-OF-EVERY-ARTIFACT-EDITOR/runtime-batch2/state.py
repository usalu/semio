import os,sys,json; sys.path.insert(0,os.path.dirname(os.path.abspath(__file__))); from rt_edit import edit,ROOT,COPY,T
C='🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/🎞️app-frame/📬️reply-prefix/'
edit(C+'🦀️.rs','26|27|28|29|30|31|32=>{}','26|27|28|29|30|31|32|33|34|35=>{}')
for base in (ROOT,COPY):
    p=base+'/'+C+'🧪️tests/🔣️.json'; s=open(p,encoding='utf8').read(); law=json.loads(s)
    if len(law['modes'])==33:
        s=s.replace('{"tag":32,"mode":"direct"}],','{"tag":32,"mode":"direct"},{"tag":33,"mode":"direct"},{"tag":34,"mode":"direct"},{"tag":35,"mode":"direct"}],',1)
        rows=''.join(json.dumps({"bytes":[t,42],"replyTo":"42","done":False,"transaction":False,"valid":True},separators=(',',':'))+',' for t in (33,34,35))
        s=s.replace('"cases":[','"cases":['+rows,1); assert len(json.loads(s)['modes'])==36; open(p,'w',encoding='utf8').write(s)
    p=base+'/'+C+'🧪️tests/🧬️.json'; s=open(p,encoding='utf8').read()
    s=s.replace('"minItems":33,"maxItems":33','"minItems":36,"maxItems":36').replace('"maximum":32}','"maximum":35}'); json.loads(s); open(p,'w',encoding='utf8').write(s)
for f in ('🔣️.json','🧬️.json'): open(T+'/kept-files.txt','a',encoding='utf8').write(C+'🧪️tests/'+f+'\n')
edit(C+'🧪️tests/🦀️.rs','#[path = "../../🌱️emit/🧪️.rs"]\nmod emit_tests;','''/// 🏷️ Every tag the frame encoder writes is classified: an unclassified reply is dropped by the host, which then reports the command as settled.
#[test]
fn every_tag_the_frame_encoder_writes_has_a_reply_mode(){
 let source=include_str!("../../../🗜️codec/🎞️frame-codec/🦀️.rs");let encoder=source.split_once("pub async fn encode_app_frame").unwrap().1.split_once("/// 📥️ Decodes one").unwrap().0;
 let mut written:Vec<u64>=encoder.split("\\n        AppFrame::").skip(1).filter_map(|arm|arm.split("out.push(").skip(1).find_map(|push|push.split_once(')').and_then(|(tag,_)|tag.parse().ok()))).collect();
 written.push(23);written.sort_unstable();
 let law:serde_json::Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();let declared:Vec<u64>=law["modes"].as_array().unwrap().iter().map(|row|row["tag"].as_u64().unwrap()).collect();
 assert_eq!(written,declared,"the frame encoder and the reply modes name different tags");
 for tag in declared{assert!(app_frame_reply_prefix(&[tag as u8,1,1]).is_some(),"tag {tag} has no reply prefix");}
 let state=semio_framework_async::block_on(encode_app_frame(&AppFrame::State{in_reply_to:7,state:vec![1;4096]}));assert!(app_frame_reply_prefix(&state).unwrap().answers(7));
}

#[path = "../../🌱️emit/🧪️.rs"]
mod emit_tests;''')
W='🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/📨️plugin-artifact-channel/🔁️exchange-turns/🦀️.rs'
edit(W,'        let mut published: Vec<String> = Vec::new();\n','        let mut published: Vec<String> = Vec::new();\n        let mut unreadable: Vec<u8> = Vec::new();\n')
edit(W,'for effect in &turn.effects { Self::admit_reply_frame(pending, instance, seq, effect); }','for effect in &turn.effects { unreadable.extend(Self::admit_reply_frame(pending, instance, seq, effect)); }')
edit(W,'self.await_response(instance, seq, &mut pending.response, scope, matches!','self.await_response(instance, seq, &mut pending.response, unreadable, scope, matches!')
edit(W,'''    fn admit_reply_frame(pending: &mut PendingExchange, instance: u32, seq: u64, effect: &semio_framework::kernel::Effect) {
        let Some(payload) = shell_app_frame_payload(instance, effect) else {
            return;
        };
        let Some(prefix)=store::app_frame_reply_prefix(payload)else{return};
        if prefix.done && pending.response.holds_frame() {
            return;
        }
        if prefix.answers(seq) {
            pending.response.admit_frame(payload);
        }
    }
''','''    fn admit_reply_frame(pending: &mut PendingExchange, instance: u32, seq: u64, effect: &semio_framework::kernel::Effect) -> Option<u8> {
        let payload = shell_app_frame_payload(instance, effect)?;
        let Some(prefix) = store::app_frame_reply_prefix(payload) else { return payload.first().copied() };
        if !(prefix.done && pending.response.holds_frame()) && prefix.answers(seq) {
            pending.response.admit_frame(payload);
        }
        None
    }
''')
edit(W,'fn await_response(&mut self, instance: u32, seq: u64, response: &mut PendingResponsePage, scope','fn await_response(&mut self, instance: u32, seq: u64, response: &mut PendingResponsePage, mut unreadable: Vec<u8>, scope')
edit(W,'let Some(prefix) = store::app_frame_reply_prefix(payload) else { continue; };','let Some(prefix) = store::app_frame_reply_prefix(payload) else { unreadable.extend(payload.first()); continue; };')
edit(W,'                response.stamp_settled();\n','''                if !unreadable.is_empty() {
                    return Err(Fault { code: "channel.not-wired".to_string(), message: format!("the guest answered command seq {seq} with frame tag(s) {unreadable:?} this gateway cannot classify") });
                }
                response.stamp_settled();
''')
# the reactor end-to-end law of the queued batch also reads the state and classifies every answer
for script in (os.path.dirname(os.path.abspath(__file__))+'/apply.py',T+'/runtime-batch2/apply.py'):
    s=open(script,encoding='utf8').read()
    if 'ReadState' in s: continue
    s=s.replace("        # view lane\n","""        # view lane
        s=s.replace('        (34, protocol::AppCommand::ApplyViewOps { seq: 34,','        (35, protocol::AppCommand::ReadState { seq: 35 }),\\n        (34, protocol::AppCommand::ApplyViewOps { seq: 34,',1)
        s=s.replace('    assert!(matches!(answers[3], protocol::AppFrame::Error { .. }), "{:?}", answers[3]);','    assert!(matches!(answers[3], protocol::AppFrame::State { in_reply_to: 35, .. }), "{:?}", answers[3]);\\n    assert!(matches!(answers[4], protocol::AppFrame::Error { .. }), "{:?}", answers[4]);',1)
""",1)
    s=s.replace("protocol::AppFrame::Config { .. } | protocol::AppFrame::Done","protocol::AppFrame::Config { .. } | protocol::AppFrame::State { .. } | protocol::AppFrame::Done")
    s=s.replace("                frame @ (protocol::AppFrame::Draft { .. }","                reply @ (protocol::AppFrame::Draft { .. }").replace("=> answer = Some(frame),\n                _ => {}","=> {\n                    assert!(protocol::app_frame_reply_prefix(&frame).is_some_and(|prefix| prefix.answers(seq)), \"the host must classify the answer to seq {seq}: tag {:?}\", frame.first());\n                    answer = Some(reply)\n                }\n                _ => {}")
    open(script,'w',encoding='utf8').write(s)
