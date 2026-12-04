//! 🧾️ Extracts mutation aggregates and hot leaves from the shared Rust tokens.

use super::rust_syntax::tokens::{Kind,Token};
use std::collections::{BTreeMap,BTreeSet,HashSet};

#[derive(Default)]
pub(super) struct Aggregate {
    pub name:String,pub kind:String,pub line:usize,pub keys:BTreeSet<String>,pub variants:usize,
}

pub(super) fn token<'a>(tokens:&[Token<'a>],at:usize)->&'a str {tokens.get(at).map_or("",|token|token.text)}

pub(super) fn close(tokens:&[Token<'_>],open:usize)->usize {
    let mut depth=0isize;
    for (at,value) in tokens.iter().enumerate().skip(open){
        match value.text{"("|"["|"{"=>depth+=1,")"|"]"|"}"=>{depth-=1;if depth==0{return at;}},_=>{}}
    }
    tokens.len().saturating_sub(1)
}

pub(super) fn split(tokens:&[Token<'_>],from:usize,to:usize)->Vec<(usize,usize)> {
    let mut output=Vec::new();let mut start=from;let mut depth=0isize;
    for at in from..to.min(tokens.len()) {
        match tokens[at].text {
            "("|"["|"{"=>depth+=1,")"|"]"|"}"=>depth-=1,
            "," if depth==0=>{output.push((start,at));start=at+1;},_=>{},
        }
    }
    if start<to{output.push((start,to));}
    output
}

pub(super) fn attributes(tokens:&[Token<'_>],mut at:usize)->(usize,Vec<(usize,usize)>) {
    let mut result=Vec::new();
    while token(tokens,at)=="#"&&token(tokens,at+1)=="[" {
        let stop=close(tokens,at+1);
        result.push((at+2,stop));at=stop+1;
    }
    (at,result)
}

pub(super) fn visible(tokens:&[Token<'_>],at:usize)->usize {
    if token(tokens,at)!="pub"{return at;}
    if token(tokens,at+1)=="("{close(tokens,at+1)+1}else{at+1}
}

pub(super) fn aggregates(tokens:&[Token<'_>],derive:&str,attribute:&str)->Vec<Aggregate> {
    let mut found=Vec::new();let mut index=0;
    while index<tokens.len(){
        let (next,attrs)=attributes(tokens,index);
        if attrs.is_empty(){index+=1;continue;}
        index=next;
        let start=visible(tokens,next);
        let (kind,name)=(token(tokens,start),token(tokens,start+1));
        if !matches!(kind,"struct"|"enum")||name.is_empty(){continue;}
        let derived=attrs.iter().any(|&(from,to)|token(tokens,from)=="derive"
            &&tokens.get(from+1..to).is_some_and(|tokens|tokens.iter().any(|value|value.kind==Kind::Identifier&&value.text==derive)));
        if !derived{continue;}
        let mut keys=BTreeSet::new();
        for (from,_) in attrs {
            if token(tokens,from)!=attribute||token(tokens,from+1)!="("{continue;}
            let end=close(tokens,from+1);
            for (at,stop) in split(tokens,from+2,end){
                if at<stop&&tokens[at].kind==Kind::Identifier{keys.insert(tokens[at].text.into());}
            }
        }
        let body=(start+2..tokens.len()).find(|&at|matches!(tokens[at].text,"{"|";"));
        let variants=body.filter(|&at|kind=="enum"&&tokens[at].text=="{")
            .map_or(0,|open|split(tokens,open+1,close(tokens,open)).into_iter().filter(|&(from,stop)|attributes(tokens,from).0<stop).count());
        found.push(Aggregate{name:name.into(),kind:kind.into(),line:tokens[start+1].line,keys,variants});
    }
    found
}

pub(super) fn hot_types<'a>(tokens:&[Token<'a>],hot:&HashSet<&str>,keywords:&[&str])->BTreeSet<&'a str> {
    let mut found=BTreeSet::new();let mut index=0;
    let mut collect=|from:usize,to:usize|{
        for value in tokens.iter().skip(from).take(to.saturating_sub(from)+1){
            if value.kind==Kind::Identifier&&hot.contains(value.text){found.insert(value.text);}
        }
    };
    while index<tokens.len(){
        let value=&tokens[index];
        if value.kind!=Kind::Identifier||!keywords.contains(&value.text)||tokens.get(index+1).is_none_or(|value|value.kind!=Kind::Identifier){index+=1;continue;}
        let mut depth=0u32;let mut stop=index+2;
        while let Some(next)=tokens.get(stop){
            match next.text {
                "<"=>depth+=1,
                ">" if depth>0&&token(tokens,stop-1)!="-"=>depth-=1,
                ";" if depth==0=>break,
                "("|"{" if depth==0&&value.text!="type"=>break,
                _=>{},
            }
            stop+=1;
        }
        if value.text=="type"{collect(index+2,stop);}
        else if stop<tokens.len()&&tokens[stop].text!=";"{collect(stop,close(tokens,stop));}
        index=stop+1;
    }
    found
}

pub(super) type Leaves=BTreeMap<String,BTreeSet<String>>;
