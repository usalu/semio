//! 🔢️ Evaluates Cargo registry requirements for the lock diagnostics.

use std::cmp::Ordering;

#[derive(Clone, Copy, PartialEq, Eq)]
struct Version<'a>{ core:[u64;3],pre:&'a str }

impl Ord for Version<'_> {
    fn cmp(&self,other:&Self)->Ordering {
        self.core.cmp(&other.core).then_with(||self.pre.is_empty().cmp(&other.pre.is_empty())).then(self.pre.cmp(other.pre))
    }
}
impl PartialOrd for Version<'_> { fn partial_cmp(&self,other:&Self)->Option<Ordering>{Some(self.cmp(other))} }

fn suffix(value:&str)->bool {!value.is_empty()&&value.bytes().all(|byte|byte.is_ascii_alphanumeric()||matches!(byte,b'.'|b'-'))}

fn core(value:&str)->Option<u64> {
    (!value.is_empty()&&value.bytes().all(|byte|byte.is_ascii_digit())).then(||value.parse().ok()).flatten()
}

fn version(value:&str)->Option<Version<'_>> {
    let value=value.trim();
    let value=if let Some((core,build))=value.split_once('+'){if !suffix(build){return None;}core}else{value};
    let (version,pre)=if let Some((core,pre))=value.split_once('-'){if !suffix(pre){return None;}(core,pre)}else{(value,"")};
    let mut parts=version.split('.');
    let core=[core(parts.next()?)?,core(parts.next()?)?,core(parts.next()?)?];
    parts.next().is_none().then_some(Version{core,pre})
}

#[derive(Clone,Copy)]
struct Comparator<'a>{operator:&'a str,floor:Version<'a>,size:usize,wild:bool}

fn comparator(value:&str)->Option<Comparator<'_>>{
    let value=value.trim();
    let operator=[">=","<=","=",">","<","^","~"].into_iter().find(|operator|value.starts_with(operator)).unwrap_or("");
    let value=value.strip_prefix(operator)?.trim_start();
    let (version,pre)=if let Some((core,pre))=value.split_once('-'){if !suffix(pre){return None;}(core,pre)}else{(value,"")};
    let mut numeric=[0;3];let mut stopped=false;let mut size=0;
    for (index,part) in version.split('.').enumerate(){
        if index>=3{return None;}
        if matches!(part,"*"|"x"|"X"){stopped=true;continue;}
        let digit=core(part)?;
        if !stopped{numeric[index]=digit;size+=1;}
    }
    let floor=Version{core:numeric,pre};
    Some(Comparator{operator,floor,size,wild:stopped})
}

impl Comparator<'_> {
    fn accepts(self,version:Version<'_>)->bool {
        let Self{operator,floor,size,wild}=self;
        if size==0{return true;}
        let [major,minor,patch]=floor.core;
        let bump=|axis:usize|{
            let core=match axis{0=>[major.saturating_add(1),0,0],1=>[major,minor.saturating_add(1),0],_=>[major,minor,patch.saturating_add(1)]};
            Version{core,pre:""}
        };
        let next=bump(size-1);
        let in_range=|upper|version>=floor&&version<upper;
        match operator {
            "" if wild=>in_range(next),
            "=" if size==3=>version==floor,
            "="=>in_range(next),
            ">" if size==3=>version>floor,
            ">"=>version>=next,
            ">="=>version>=floor,
            "<"=>version<floor,
            "<=" if size==3=>version<=floor,
            "<="=>version<next,
            "~"=>in_range(bump(usize::from(size>1))),
            _=>in_range(bump(if major>0||size==1{0}else if minor>0||size==2{1}else{2})),
        }
    }
}

pub(super) fn satisfies(locked:&str,requirement:&str)->bool {
    let Some(version)=version(locked)else{return false};
    let mut anchor=version.pre.is_empty();
    for part in requirement.split(','){
        let Some(one)=comparator(part)else{return false};
        if !one.accepts(version){return false;}
        anchor|=one.size==3&&!one.floor.pre.is_empty()&&version.core==one.floor.core;
    }
    anchor
}
