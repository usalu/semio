#[derive(Clone,Copy,PartialEq,Eq)]
struct Owner { actor:u64, instance:u64, operation:u64, generation:u64 }
#[derive(Clone,Copy,PartialEq,Eq,PartialOrd,Ord)]
enum Phase { Read, Decode, Encode, Adopt, Publish }
#[derive(Clone,Copy,PartialEq,Eq)]
struct Observation { phase:Phase, consumed:u64, source_bytes:u64, work:u64 }
fn phase(code:u8)->Option<Phase>{
    Some(match code { 0=>Phase::Read, 1=>Phase::Decode, 2=>Phase::Encode, 3=>Phase::Adopt, 4=>Phase::Publish, _=>return None })
}
fn parse(state:&[u8],work:u64)->Option<Observation>{
    let bytes:&[u8;18]=state.try_into().ok()?;
    if bytes[0]!=1{return None}
    let phase=phase(bytes[1])?;
    let consumed=u64::from_le_bytes(bytes[2..10].try_into().ok()?);
    let source_bytes=u64::from_le_bytes(bytes[10..18].try_into().ok()?);
    (consumed<=source_bytes).then_some(Observation{phase,consumed,source_bytes,work})
}
fn observe(expected:Owner,actual:Owner,natural_file:bool,previous:&mut Option<Observation>,state:&[u8],work:u64)->&'static str{
    if expected!=actual || !natural_file{return "foreign"}
    let Some(next)=parse(state,work) else{return "malformed"};
    if let Some(before)=*previous {
        if next.source_bytes!=before.source_bytes || next.phase<before.phase || next.consumed<before.consumed || next.work<before.work{return "regressed"}
        if next==before{return "duplicate"}
    }
    *previous=Some(next);
    "publish"
}
fn main(){
    for case in std::env::args().skip(1).collect::<Vec<_>>().chunks_exact(3){
        let parse_owner=|text:&str|{
            let fields:Vec<u64>=text.split(',').map(|part|part.parse().unwrap()).collect();
            Owner{actor:fields[0],instance:fields[1],operation:fields[2],generation:fields[3]}
        };
        let expected=parse_owner(&case[0]);
        let mut previous=None;
        for row in case[2].split(';'){
            let parts:Vec<&str>=row.split('/').collect();
            let state=parts[1].as_bytes().chunks_exact(2).map(|pair|u8::from_str_radix(std::str::from_utf8(pair).unwrap(),16).unwrap()).collect::<Vec<_>>();
            let outcome=observe(expected,parse_owner(parts[0]),case[1]=="natural",&mut previous,&state,parts[2].parse().unwrap());
            print!("{outcome} ");
        }
        println!();
    }
}
