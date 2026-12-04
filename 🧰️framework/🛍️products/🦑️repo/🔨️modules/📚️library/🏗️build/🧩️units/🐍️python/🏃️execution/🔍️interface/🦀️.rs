//! 🔎️ Projects the authored Python API and import checks over verified source text.

use semio_framework_hash::sha256_hex;
use semio_framework_repo_library_build_unit_planner::{
    parse_python_import,python_header_body,python_tokens::{self,delta,Kind,Token},PythonImport,
};
use std::collections::{BTreeSet,HashSet};

const CANCELLED:i32=130;
const REFUSED:i32=75;

struct Statement<'a>{depth:usize,line:usize,tokens:Vec<Token<'a>>}

fn statements<'a>(text:&'a str,cancelled:&dyn Fn()->bool)->Result<Vec<Statement<'a>>,i32>{
    let mut statements=Vec::new();
    python_tokens::lines(text,cancelled,|line|{
        let mut start=0;
        let mut depth=line.depth;
        if let Some(after)=python_header_body(&line.tokens){
            if line.tokens.get(after.saturating_sub(1)).is_some_and(|token|token.text==":"){
                statements.push(Statement{depth,line:line.line,tokens:line.tokens[..after-1].to_vec()});
                start=after;
                depth+=1;
            }else{
                statements.push(Statement{depth,line:line.line,tokens:line.tokens});
                return Ok(());
            }
        }
        let mut brackets=0;
        for (index,token) in line.tokens.iter().enumerate().skip(start){
            if token.kind==Kind::Other{brackets+=delta(token.text);}
            if brackets==0&&token.text==";"{
                if start<index{statements.push(Statement{depth,line:line.line,tokens:line.tokens[start..index].to_vec()});}
                start=index+1;
            }
        }
        if start<line.tokens.len(){statements.push(Statement{depth,line:line.line,tokens:line.tokens[start..].to_vec()});}
        Ok(())
    })?;
    Ok(statements)
}

fn at<'a>(tokens:&[Token<'a>],index:usize)->&'a str{tokens.get(index).map_or("",|token|token.text)}
fn render(tokens:&[Token<'_>])->String{tokens.iter().map(|token|token.text).collect::<Vec<_>>().join(" ")}
fn public(name:&str,exported:&HashSet<&str>)->bool{
    exported.contains(name)||!name.starts_with('_')||name.starts_with("__")&&name.ends_with("__")&&name.len()>4
}
fn string_content(text:&str)->&str{
    let start=text.find(['\'','"']).unwrap_or(0);
    let at=&text[start..];
    let delimiter=if at.as_bytes().get(..3).is_some_and(|part|part.iter().all(|byte|*byte==part[0])){3}else{1};
    &at[delimiter..at.len()-delimiter]
}
fn header(tokens:&[Token<'_>])->String{
    let mut depth=0;
    let mut parts=Vec::new();
    for (index,token) in tokens.iter().enumerate(){
        if token.text==","&&depth==1&&at(tokens,index+1)==")"{continue;}
        depth+=delta(token.text);
        parts.push(token.text);
    }
    parts.join(" ")
}
fn equals<'a,'b>(tokens:&'a [Token<'b>])->impl Iterator<Item=usize>+'a{
    let mut depth=0;
    tokens.iter().enumerate().filter_map(move |(index,token)|{
        depth+=delta(token.text);
        (depth==0&&token.text=="=").then_some(index)
    })
}
fn target_names<'a>(tokens:&[Token<'a>])->Vec<&'a str>{
    let mut access=Vec::new();
    let mut found=Vec::new();
    for (index,token) in tokens.iter().enumerate(){
        let previous=index.checked_sub(1).and_then(|index|tokens.get(index));
        if delta(token.text)>0{
            access.push(previous.is_some_and(|previous|previous.kind==Kind::Name||matches!(previous.text,")"|"]")));
            continue;
        }
        if delta(token.text)<0{access.pop();continue;}
        if token.kind!=Kind::Name||access.iter().any(|&value|value)||previous.is_some_and(|value|value.text==".")
            || matches!(at(tokens,index+1),"."|"("|"["){continue;}
        if !matches!(token.text,"None"|"True"|"False"|"in"|"for"|"async"|"await"|"not"|"and"|"or"|"is"|"lambda"|"if"|"else"|"as"|"with"|"yield"){
            found.push(token.text);
        }
    }
    found
}

#[derive(Clone,Copy,PartialEq,Eq)]
enum Scope{Function,Class,Private,Compound}

pub struct ImportUse{pub import:PythonImport,pub line:usize,pub guarded:bool}
pub struct Facts{pub api:String,pub names:BTreeSet<String>,pub dynamic:bool,pub imports:Vec<ImportUse>}

pub fn analyze(text:&str,init:bool,body_returns:bool,cancelled:&dyn Fn()->bool)->Result<Facts,i32>{
    let statements=statements(text,cancelled)?;
    let mut exported=HashSet::new();
    for statement in &statements{
        let tokens=&statement.tokens;
        if statement.depth==0&&at(tokens,0)=="__all__"&&matches!(at(tokens,1),"="|"+="|":"|"."){
            exported.extend(tokens.iter().filter(|token|token.kind==Kind::String).map(|token|string_content(token.text)));
        }
    }
    let(mut stack,mut pending,mut names,mut api,mut imports,mut dynamic)=(Vec::new(),Vec::new(),BTreeSet::new(),vec!["polyglot-python-api-v1".to_owned()],Vec::new(),false);
    for (index,statement) in statements.iter().enumerate(){
        if cancelled(){return Err(CANCELLED);}
        let tokens=&statement.tokens;
        while stack.last().is_some_and(|(depth,_)|statement.depth<=*depth){stack.pop();}
        let skipped=stack.iter().any(|(_,kind)|matches!(kind,Scope::Function|Scope::Private));
        let module=!skipped&&!stack.iter().any(|(_,kind)|*kind==Scope::Class);
        let first=at(tokens,0);
        let depth=stack.len();
        dynamic|=tokens.iter().any(|token|token.kind==Kind::Name&&matches!(token.text,"globals"|"vars"|"setattr"|"exec"|"__dict__"|"__getattr__"|"locals"));
        if matches!(first,"from"|"import"){
            if let Some(import)=parse_python_import(tokens){
                if !skipped{
                    if module{
                        for (name,_) in &import.bound{
                            if name=="*"{dynamic=true;}else{names.insert(name.clone());}
                        }
                    }
                    if import.bound.iter().any(|(name,redundant)|*redundant||name=="*"||exported.contains(name.as_str())||init){
                        api.push(format!("{depth}|{}",render(tokens)));
                    }
                }
                imports.push(ImportUse{import,line:statement.line,guarded:stack.iter().any(|(_,kind)|*kind==Scope::Compound)});
            }
            continue;
        }
        if first=="global"&&skipped{
            names.extend(tokens.iter().skip(1).filter(|token|token.kind==Kind::Name).map(|token|token.text.to_owned()));
        }
        if skipped{continue;}
        if first=="@"{pending.push(render(tokens));continue;}
        let head_index=usize::from(first=="async");
        let head=at(tokens,head_index);
        if matches!(head,"def"|"class"){
            let name=at(tokens,head_index+1);
            if module{names.insert(name.into());}
            let exposed=public(name,&exported);
            if exposed{
                api.extend(pending.drain(..).map(|decorator|format!("{depth}|{decorator}")));
                let mut row=format!("{depth}|{}",header(tokens));
                if head=="def"&&body_returns&&!tokens.iter().any(|token|token.text=="->"){
                    let mut body=Vec::new();
                    for entry in &statements[index+1..]{
                        if entry.depth<=statement.depth{break;}
                        if cancelled(){return Err(CANCELLED);}
                        body.push(format!("{}:{}",entry.depth,render(&entry.tokens)));
                    }
                    row.push_str(&format!(" body:{}",sha256_hex(body.join("\n").as_bytes())));
                }
                api.push(row);
            }
            pending.clear();
            let kind=if head=="def"{Scope::Function}else if exposed{Scope::Class}else{Scope::Private};
            stack.push((statement.depth,kind));
            continue;
        }
        pending.clear();
        if module{
            names.extend(tokens.windows(2).filter(|pair|pair[0].kind==Kind::Name&&pair[1].text==":=").map(|pair|pair[0].text.to_owned()));
        }
        if matches!(head,"if"|"elif"|"else"|"try"|"except"|"finally"|"with"|"for"|"while"){
            api.push(format!("{depth}|{}",render(tokens)));
            if module&&head=="for"{
                let end=tokens.iter().position(|token|token.text=="in").unwrap_or(1);
                names.extend(target_names(&tokens[1..end]).into_iter().map(str::to_owned));
            }
            if module&&head=="with"{
                for (start,_) in tokens.iter().enumerate().filter(|(_,token)|token.text=="as"){
                    let mut brackets=0;
                    let end=(start+1..tokens.len()).find(|&index|{
                        brackets+=delta(tokens[index].text);
                        brackets<0||brackets==0&&tokens[index].text==","
                    }).unwrap_or(tokens.len());
                    names.extend(target_names(&tokens[start+1..end]).into_iter().map(str::to_owned));
                }
            }
            stack.push((statement.depth,Scope::Compound));
            continue;
        }
        if tokens.first().is_some_and(|token|token.kind==Kind::Name)&&at(tokens,1)==":"{
            let rest=&tokens[2..];
            let equals=equals(rest).next();
            let annotation=&rest[..equals.unwrap_or(rest.len())];
            let value=equals.map_or(&[][..],|index|&rest[index+1..]);
            if module{names.insert(first.into());}
            if public(first,&exported){
                let mut row=format!("{depth}|{first} : {}",render(annotation));
                if !value.is_empty()&&(stack.last().is_some_and(|(_,kind)|*kind==Scope::Class)
                    ||annotation.iter().any(|token|token.text=="Final")){
                    row.push_str(&format!(" = {}",render(value)));
                }
                api.push(row);
            }
            continue;
        }
        let(mut start,mut targets)=(0,Vec::new());
        for end in equals(tokens){
            let segment=&tokens[start..end];
            if segment.is_empty()||segment.iter().any(|token|token.kind==Kind::Name&&token.text=="lambda"){break;}
            targets.extend(target_names(segment));
            start=end+1;
        }
        if start>0{
            if module{names.extend(targets.iter().map(|&name|name.to_owned()));}
            if targets.into_iter().any(|name|public(name,&exported)){api.push(format!("{depth}|{}",render(tokens)));}
        }else if first=="__all__"{api.push(format!("{depth}|{}",render(tokens)));}
    }
    let description=if dynamic{"*".into()}else{names.iter().map(String::as_str).collect::<Vec<_>>().join(",")};
    api.push(format!("names|{description}"));
    let api=api.join("\n");
    if api.len()>16*1024*1024{return Err(REFUSED);}
    Ok(Facts{api,names,dynamic,imports})
}

#[cfg(test)]
mod tests{
    use super::*;
    use serde_json::{json,Value};

    #[test]
    fn neutral_api_and_import_vectors(){
        let fixture:Value=serde_json::from_str(include_str!("../../../🧪️tests/🔣️.json")).unwrap();
        for row in fixture["python"]["analyze"].as_array().unwrap(){
            let facts=analyze(row["source"].as_str().unwrap(),row["init"]==true,false,&||false)
                .unwrap_or_else(|code|panic!("{} refused with {code}",row["name"]));
            let mut imports=facts.imports.into_iter().map(|row|{
                let import=row.import;
                json!([import.module,import.level,import.names])
            }).collect::<Vec<_>>();
            imports.sort_by_key(Value::to_string);
            let mut expected=row["expect"]["imports"].as_array().unwrap().clone();
            expected.sort_by_key(Value::to_string);
            assert_eq!(imports,expected,"{}",row["name"]);
            assert_eq!(json!(facts.names),row["expect"]["names"],"{}",row["name"]);
            assert_eq!(json!(facts.dynamic),row["expect"]["dynamic"],"{}",row["name"]);
        }
        for row in fixture["python"]["pairs"].as_array().unwrap(){
            let read=|field:&str|analyze(row[field].as_str().unwrap(),row["init"]==true,
                row["unannotatedReturns"]=="body",&||false).unwrap_or_else(|code|panic!("{} refused with {code}",row["name"]));
            assert_eq!(read("before").api==read("after").api,row["same"]==true,"{}",row["name"]);
        }
    }
}
