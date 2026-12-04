//! 🎛️ Selects owned Rust source under an explicit compiler configuration.

use super::syntax::{Kind,Token,string_value,token_pairs,tokens};
use std::collections::HashSet;

pub(super) fn token<'a>(tokens:&[Token<'a>],at:usize)->&'a str {tokens.get(at).map_or("",|value|value.text)}
fn pair(pairs:&[Option<usize>],at:usize)->Option<usize>{pairs.get(at).copied().flatten()}

pub(super) fn ranges(tokens:&[Token<'_>],pairs:&[Option<usize>],from:usize,to:usize)->Vec<(usize,usize)> {
    let mut at=from;let mut start=from;let mut result=Vec::new();
    while at<to {
        if token(tokens,at)==","{result.push((start,at));start=at+1;at+=1;}
        else{at=pair(pairs,at).filter(|close|*close>at).map_or(at+1,|close|close+1);}
    }
    if start<to{result.push((start,to));}
    result
}

pub(super) fn attrs(tokens:&[Token<'_>],pairs:&[Option<usize>],mut at:usize)->(usize,Vec<(usize,usize)>){
    let mut found=Vec::new();
    while token(tokens,at)=="#"&&token(tokens,at+1)=="[" {
        let Some(end)=pair(pairs,at+1)else{break};
        found.push((at+2,end));at=end+1;
    }
    (at,found)
}

pub(super) fn visible(tokens:&[Token<'_>],pairs:&[Option<usize>],at:usize)->usize {
    if token(tokens,at)!="pub"{return at;}
    if token(tokens,at+1)=="("{pair(pairs,at+1).map_or(at+1,|value|value+1)}else{at+1}
}

fn matches(tokens:&[Token<'_>],pairs:&[Option<usize>],from:usize,to:usize,known:&HashSet<&str>,depth:usize)->Option<bool> {
    if from>=to||depth>=64||tokens.get(from)?.kind!=Kind::Identifier{return None;}
    let head=token(tokens,from);
    if token(tokens,from+1)=="("{
        let close=pair(pairs,from+1)?;
        if close+1!=to||!matches!(head,"all"|"any"|"not"){return None;}
        let values=ranges(tokens,pairs,from+2,close).into_iter().filter(|(a,b)|a<b)
            .map(|(a,b)|matches(tokens,pairs,a,b,known,depth+1)).collect::<Option<Vec<_>>>()?;
        return match head {"all"=>Some(values.into_iter().all(|value|value)),"any"=>Some(values.into_iter().any(|value|value)),
            _ if values.len()==1=>Some(!values[0]),_=>None};
    }
    if to==from+1{return (head!="feature").then(||known.contains(head));}
    if to!=from+3||token(tokens,from+1)!="="{return None;}
    let value=string_value(tokens.get(from+2)?)?;
    Some(known.contains(format!("{head}={value}").as_str()))
}

fn opens_generic(tokens:&[Token<'_>],at:usize)->bool {
    let Some(previous)=at.checked_sub(1).and_then(|at|tokens.get(at))else{return true};
    if previous.text=="::"{return true;}
    if previous.kind==Kind::Identifier{
        let mut chars=previous.text.chars();return chars.next().is_some_and(char::is_uppercase)&&chars.any(char::is_lowercase);
    }
    previous.kind==Kind::Other&&!matches!(previous.text,")"|"]"|"}")&&previous.text.chars().all(|c|!c.is_alphanumeric())
}

fn construct_end(tokens:&[Token<'_>],pairs:&[Option<usize>],start:usize,limit:usize)->Option<usize>{
    if start>=limit{return None;}
    let head=visible(tokens,pairs,start);
    let (word,next)=(token(tokens,head),token(tokens,head+1));
    let item=matches!(word,"fn"|"struct"|"enum"|"trait"|"impl"|"type"|"mod"|"static"|"use"|"extern"|"macro_rules"|"let")
        ||word=="const"&&next!="{"
        ||matches!(word,"unsafe"|"async")&&matches!(next,"fn"|"impl"|"trait"|"extern"|"mod"|"unsafe")
        ||word=="union"&&tokens.get(head+1).is_some_and(|value|value.kind==Kind::Identifier);
    let mut angle=0u32;let mut at=start;
    while at<limit {
        let text=token(tokens,at);
        if text=="<"&&(angle>0||opens_generic(tokens,at)){angle+=1;at+=1;continue;}
        if angle>0&&matches!(text,">"|">>"){angle=angle.saturating_sub(text.len() as u32);at+=1;continue;}
        let stop=pair(pairs,at).filter(|last|*last>at).unwrap_or(at);
        if text==";"||angle==0&&(text=="{"||text==","&&!item){
            let next=token(tokens,stop+1);
            if text=="{"&&matches!(next,"else"|"."|"?"|"=>"|"="|"|"){at=stop+1;angle=0;continue;}
            return Some(stop+usize::from(matches!(next,";"|",")));
        }
        at=stop+1;
    }
    (angle==0).then_some(limit-1)
}

struct Selector<'a>{source:&'a str,tokens:Vec<Token<'a>>,pairs:Vec<Option<usize>>,known:HashSet<&'a str>}

impl Selector<'_> {
    fn annotation(&self,start:usize,end:usize,depth:usize)->Option<Option<String>> {
        if depth>=64||start>=end{return None;}
        let tokens=&self.tokens;let pairs=&self.pairs;
        let head=token(tokens,start);
        let original=||self.source[tokens[start].byte_start..tokens[end-1].byte_end].to_owned();
        if matches!(head,"test"|"bench")&&end==start+1{return Some(self.known.contains("test").then(original));}
        if !matches!(head,"cfg"|"cfg_attr"){return Some(Some(original()));}
        if token(tokens,start+1)!="("||pair(pairs,start+1)!=Some(end-1){return None;}
        if head=="cfg"{
            return Some(matches(tokens,pairs,start+2,end-1,&self.known,0)?.then(String::new));
        }
        let parts=ranges(tokens,pairs,start+2,end-1);
        let &(a,b)=parts.first()?;
        if parts.len()<2||a==b{return None;}
        if !matches(tokens,pairs,a,b,&self.known,0)?{return Some(Some(String::new()));}
        let mut result=Vec::new();
        for &(from,to) in &parts[1..] {
            match self.annotation(from,to,depth+1)? {
                None=>return Some(None),Some(value) if !value.is_empty()=>result.push(format!("#[{value}]")),Some(_)=>{},
            }
        }
        Some(Some(result.join(" ")))
    }
}

struct Edit {start:usize,end:usize,text:String}

/// ✂️ Resolves cfg and cfg_attr while preserving active source positions outside the selected constructs.
pub(super) fn select(source:&str,cfg:&[&str],cancelled:&dyn Fn()->bool)->Option<String>{
    if !source.contains('#'){return Some(source.to_owned());}
    let tokens=tokens(source);let pairs=token_pairs(&tokens);
    if tokens.iter().zip(&pairs).any(|(token,pair)|matches!(token.text,"("|")"|"["|"]"|"{"|"}")&&pair.is_none()){return None;}
    let owner=Selector{source,tokens,pairs,known:cfg.iter().copied().collect()};
    let tokens=&owner.tokens;let pairs=&owner.pairs;
    let mut enclosure=Vec::<Option<usize>>::with_capacity(tokens.len());let mut braces=Vec::new();
    let mut limits=Vec::with_capacity(tokens.len());let mut groups=Vec::new();
    for (index,value) in tokens.iter().enumerate(){
        enclosure.push(braces.last().copied());
        match value.text{"{"=>braces.push(index),"}"=>{braces.pop();},_=>{}}
        if matches!(value.text,")"|"]"|"}"){groups.pop();}
        limits.push(groups.last().and_then(|&open|pair(pairs,open)).unwrap_or(tokens.len()));
        if matches!(value.text,"("|"["|"{"){groups.push(index);}
    }
    let mut edits=Vec::<Edit>::new();let mut at=0;
    while at<tokens.len(){
        if at%1024==0&&cancelled(){return None;}
        let word=token(tokens,at);
        if word=="macro_rules"&&token(tokens,at+1)=="!"&&tokens.get(at+2).is_some_and(|token|token.kind==Kind::Identifier){
            if let Some(end)=pair(pairs,at+3){at=end+1;continue;}
        }
        if word=="#"&&token(tokens,at+1)=="!"&&token(tokens,at+2)=="[" {
            let end=pair(pairs,at+2)?;let start=at+3;
            if !matches!(token(tokens,start),"cfg"|"cfg_attr"){at=end+1;continue;}
            let selected=owner.annotation(start,end,0)?;
            let opening=enclosure[at];
            if let Some(open)=opening {
                if open<2||token(tokens,open-2)!="mod"||tokens[open-1].kind!=Kind::Identifier{return None;}
            }
            if let Some(selected)=selected {
                let text=if selected.is_empty(){selected}else if selected.starts_with("#["){selected.replace("#[","#![")}else{format!("#![{selected}]")};
                edits.push(Edit{start:tokens[at].byte_start,end:tokens[end].byte_end,text});at=end+1;
            }else if let Some(open)=opening {
                let end=pair(pairs,open)?;
                while edits.last().is_some_and(|edit|edit.start>=tokens[open].byte_end){edits.pop();}
                edits.push(Edit{start:tokens[open].byte_end,end:tokens[end].byte_start,text:" ".into()});at=end+1;
            }else{return Some(String::new());}
            continue;
        }
        if word!="#"||token(tokens,at+1)!="["{at+=1;continue;}
        let (next,attrs)=attrs(tokens,pairs,at);
        if !attrs.iter().any(|&(from,to)|matches!(token(tokens,from),"cfg"|"cfg_attr")||matches!(token(tokens,from),"test"|"bench")&&to==from+1){at=next;continue;}
        let selected=attrs.into_iter().map(|(from,to)|owner.annotation(from,to,0)).collect::<Option<Vec<_>>>()?;
        if selected.iter().any(Option::is_none){
            let stop=construct_end(tokens,pairs,next,limits[at])?;
            edits.push(Edit{start:tokens[at].byte_start,end:tokens[stop].byte_end,text:String::new()});at=stop+1;
        }else{
            let text=selected.into_iter().flatten().filter(|value|!value.is_empty()).map(|value|if value.starts_with("#["){value}else{format!("#[{value}]")}).collect::<Vec<_>>().join(" ");
            edits.push(Edit{start:tokens[at].byte_start,end:tokens[next-1].byte_end,text});at=next;
        }
    }
    let mut selected=String::with_capacity(source.len());let mut cursor=0;
    for edit in edits {
        selected.push_str(source.get(cursor..edit.start)?);selected.push_str(&edit.text);cursor=edit.end;
    }
    selected.push_str(source.get(cursor..)?);Some(selected)
}
