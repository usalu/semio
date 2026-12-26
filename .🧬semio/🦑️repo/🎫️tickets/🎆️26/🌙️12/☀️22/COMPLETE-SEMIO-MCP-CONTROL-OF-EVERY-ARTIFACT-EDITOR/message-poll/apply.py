"""✉️ Gives the reactor's actor input a linear receiver for one-message Polls (document-backbone bind and inbound batches):
apply.py --root <tree> [--check]."""
import base64,json,os,pathlib,sys

check='--check' in sys.argv
root=pathlib.Path(sys.argv[sys.argv.index('--root')+1])
here=pathlib.Path(__file__).parent
call=root/'🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🎟️context/🌉️call'
inp=call/'📥️input'
wire=inp/'📡️wire'
edits={}

def read(path):
    return edits[path] if path in edits else path.read_text()

def replace(path,old,new):
    text=read(path)
    assert text.count(old)==1,f'{path}: {text.count(old)} x {old[:80]!r}'
    edits[path]=text.replace(old,new)

source=inp/'🦀️.rs'
replace(source,'use semio_plugin_actor_input_wire::{command_page_poll,decode,empty_poll,lifecycle_ack,ordinary_open,wake_poll};',
    'use semio_plugin_actor_input_wire::{command_page_poll,decode,empty_poll,lifecycle_ack,message_poll,ordinary_open,wake_poll};')
replace(source,'    command_page_poll_bytes:Option<u64>,\n','    command_page_poll_bytes:Option<u64>,\n    message_poll:message_poll::Receiving,\n')
replace(source,'command_page_poll_bytes:command_page_poll::select(limits),','command_page_poll_bytes:command_page_poll::select(limits),message_poll:message_poll::Receiving::new(limits),')
replace(source,'&&self.job_retirement.is_none()}','&&self.job_retirement.is_none()&&!self.message_poll.holds_partial()}')
replace(source,'            if self.retirement.is_none()&&self.input.is_some(){',
    '            if self.returned&&self.input.is_none()&&self.message_poll.holds_partial(){if !charge(cx,true,std::mem::size_of::<Option<ActorInput>>())?{return Ok(InputAdmission::Pending)}*self.input=self.message_poll.take_partial();return Ok(InputAdmission::Pending)}\n            if self.retirement.is_none()&&self.input.is_some(){')
replace(source,'            if let Some(opening)=ordinary_open::advance(',
    '            if let Some(message)=message_poll::advance(wire,&mut self.message_poll,&mut self.input,cx)?{return Ok(message.err().map(input_refusal))}\n            if let Some(opening)=ordinary_open::advance(')
replace(source,'&&self.job_retirement.is_none(),"actor input retains original decoder or payload")','&&self.job_retirement.is_none()&&!self.message_poll.holds_partial(),"actor input retains original decoder or payload")')

module=wire/'🦀️.rs'
replace(module,'#[path="🚪️ordinary-open.rs"]','#[path="✉️message-poll.rs"]\npub mod message_poll;\n\n#[path="🚪️ordinary-open.rs"]')

manifest=wire/'📦️packages/🦀️rust/Cargo.toml'
replace(manifest,'semio-framework-job = {','semio-framework-io-base64 = { path = "../../../../../../../../../../../🔨️modules/🚪️io/🔤️base64/📦️packages/🦀️rust" }\nsemio-framework-job = {')
def lockfiles():
    for folder,folders,files in os.walk(root):
        folders[:]=sorted(name for name in folders if name not in ('target','node_modules','.git','.cache'))
        if 'Cargo.lock' in files: yield pathlib.Path(folder)/'Cargo.lock'

for lock in lockfiles():
    text=read(lock); head='name = "semio-plugin-actor-input-wire"\nversion = "0.1.0"\ndependencies = [\n'
    if head not in text: continue
    start=text.index(head)+len(head); end=text.index(']\n',start); names=text[start:end].splitlines()
    if ' "semio-framework-io-base64",' not in names:
        edits[lock]=text[:start]+''.join(line+'\n' for line in sorted(names+[' "semio-framework-io-base64",'],key=lambda line:line.strip(' ",')))+text[end:]
tests=inp/'🧪️tests/🦀️.rs'
edits[tests]=read(tests)+'''
/// ✉️ A one-message Poll is admitted by its own receiver: the generic decoder never sees the wire and the work follows its bytes.
#[test]
fn a_message_poll_is_admitted_in_work_linear_in_its_wire(){
    with_input_decode_stack(||{for cancel_partial in [false,true]{check_message_poll_admission(cancel_partial)}});
}

fn check_message_poll_admission(cancel_partial:bool){
    let rows:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/🥒️wake-and-command-page-poll/🧫️message-poll.json")).unwrap();
    let row=rows.as_array().unwrap().iter().find(|row|row["name"]=="backbone batch").unwrap();
    let wire=row["wire"].as_str().unwrap().as_bytes();
    let receiver_bytes=size_of::<OriginalActorInputReceiving>();
    let stock=RetainedCloneGrant{maximum_items:1_000_000,maximum_copy_bytes:32_000_000,maximum_capacity_bytes:32_000_000,maximum_release_bytes:32_000_000,maximum_depth:128};
    let admission=RetainedCloneGrant{maximum_copy_bytes:receiver_bytes+16_384,..stock};
    let slice=RetainedCloneGrant{maximum_items:256,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:64};
    let mut caller=OriginalJobFixtureCaller::admit(OperationId(962),Generation(2),stock,clock,5_000_000,100_000);
    caller.retain_dispatch().unwrap();
    caller.admit_return_table();
    let mut receiver=funded(&mut caller,admission,|cx|{
        assert!(charge(cx,false,receiver_bytes)?);
        Ok(OriginalActorInputReceiving::new_bound(
            OriginalNativeDecodePolicy{maximum_owned_bytes:stock.maximum_capacity_bytes},
            JsonReadLimits{maximum_bytes:stock.maximum_copy_bytes as u64,maximum_allocation_bytes:stock.maximum_capacity_bytes,maximum_depth:64,maximum_items:stock.maximum_items as u64},
            wire,cx,
        ))
    });
    let(mut opened,mut closed,mut work,mut turns)=(0,0,0u128,0);
    let mut state=InputAdmission::Pending;
    while state==InputAdmission::Pending&&turns<64{
        state=funded(&mut caller,slice,|cx|{let before=cx.original_work_units_spent();let state=if cancel_partial{receiver.advance(Some(wire),cx)?}else{receiver.advance_in_turn(wire,cx)?};work+=cx.original_work_units_spent()-before;Ok(state)});
        opened+=caller.receipt().retained_capacity_bytes;
        closed+=caller.receipt().released_bytes;
        turns+=1;
        if cancel_partial&&receiver.message_poll.holds_partial(){break;}
    }
    assert!(receiver.decoder.receiver().is_none(),"the generic decoder took a canonical message wire");
    if cancel_partial{
        assert!(receiver.message_poll.holds_partial());
    }else{
        assert_eq!(state,InputAdmission::Ready);
        assert!(turns<=8+wire.len()/1_024,"{turns} steps for {} wire bytes",wire.len());
        assert!(work<=2*wire.len() as u128+2_048,"{work} work units for {} wire bytes",wire.len());
        assert!(matches!(receiver.input(),Some(ActorInput::Poll(poll))if poll.events.len()==1));
    }
    caller.cancel().cancel_now();
    for _ in 0..1024{
        if receiver.terminal_is_empty(){break;}
        let held=(!receiver.input_returned()).then_some(wire);
        funded(&mut caller,stock,|cx|cx.with_original_retirement(|cx|{
            if receiver.begin_close(held,cx)?{receiver.advance(held,cx)?;}
            Ok(())
        }));
        closed+=caller.receipt().released_bytes;
        opened+=caller.receipt().retained_capacity_bytes;
    }
    let held=||format!("returned={} closing={} input={} partial={} retirement={} outcome={} settlement={} decoder_closed={} capture_empty={}",receiver.returned,receiver.closing,receiver.input.is_some(),receiver.message_poll.holds_partial(),receiver.retirement.is_some(),receiver.outcome.is_some(),receiver.settlement.is_some(),receiver.decoder.terminal_is_empty(),receiver.capture.terminal_is_empty());
    assert!(receiver.input_returned(),"the wire loan did not come back: {}",held());
    assert!(receiver.terminal_is_empty(),"the cancelled receiver still holds something: {}",held());
    assert_eq!(opened,closed);
    caller.retire(stock);
}
'''

LIMITS='[47836160,2949668352,1946157056,1476395008,64,979000000,1000000,86415461134,256,1048576,256]'
def poll(kind,name,text):
    key='instance' if kind=='shell' else 'uri'
    return '{"Poll":{"events":[{"message":{"source":{"%s":{"%s":"%s"}},"payload":"%s"}}],"command_page":null,"cold_pair_page":null,"limits":%s}}'%(kind,key,name,text,LIMITS)
def row(label,kind,name,payload,canonical=True,wire=None):
    return {'name':label,'canonical':canonical,'source':kind,'name_of_source':name,'payload':list(payload),'wire':wire or poll(kind,name,base64.b64encode(payload).decode())}
batch=bytes((i*31+7)%256 for i in range(12_000))
rows=[row('bind command','shell','1',bytes(range(130))),row('one padding','shell','7',b'ab'),row('two padding','shell','7',b'a'),row('empty payload','backbone','actor:a',b''),
    row('unicode uri','backbone','semio://näme/✉️',b'\x00\xff\x10'),row('backbone batch','backbone','actor:document',batch),
    row('escaped uri','backbone','a\\"b',b'abc',False),row('padding inside','shell','1',b'',False,poll('shell','1','AB==ABCD')),
    row('foreign alphabet','shell','1',b'',False,poll('shell','1','ab-_')),row('short text','shell','1',b'',False,poll('shell','1','abc')),
    row('outer whitespace','shell','1',b'abc',False,' '+poll('shell','1','YWJj'))]
fixture=inp/'🧪️tests/🧫️fixtures/🥒️wake-and-command-page-poll/🧫️message-poll.json'
edits[fixture]=json.dumps(rows,ensure_ascii=False,separators=(',',':'))+'\n'
receiver=wire/'✉️message-poll.rs'
assert not receiver.exists(),f'{receiver} exists'
edits[receiver]=(here/'✉️message-poll.rs').read_text()

for path,text in edits.items():
    print(('would write ' if check else 'write ')+str(path.relative_to(root)))
    if not check: path.write_text(text)
