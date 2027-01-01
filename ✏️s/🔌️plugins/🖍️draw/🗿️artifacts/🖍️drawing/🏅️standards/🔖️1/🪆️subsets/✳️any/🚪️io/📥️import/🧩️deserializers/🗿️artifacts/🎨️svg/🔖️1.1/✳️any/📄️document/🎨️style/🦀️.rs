//! 🎨️ SVG styling: presentation attributes, stylesheet selectors, inline declarations, CSS colours and absolute or relative lengths.
//! @see <https://www.w3.org/TR/SVG11/styling.html>
use std::collections::{BTreeMap,HashSet};
use super::source::{CSS_BYTES,CSS_RULES};
pub type SvgStyle=BTreeMap<String,String>;
struct Compound {tag:Option<String>,ids:Vec<String>,classes:Vec<String>,attributes:Vec<(String,String,String)>}
pub struct SvgRule {compounds:Vec<Compound>,combinators:Vec<char>,weight:usize,declarations:Vec<(String,String,bool)>}
/// 🌳️ The element view selectors match against.
pub trait SvgElement:Copy+Eq+std::hash::Hash {
    fn tag(&self)->&str;
    fn attribute(&self,name:&str)->Option<String>;
    fn parent(&self)->Option<Self>;
    fn previous(&self)->Option<Self>;
}
const SELECTOR_PARTS:usize=16;
pub const SVG_PRESENTATION:&[&str]=&["fill","fill-rule","fill-opacity","stroke","stroke-width","stroke-opacity","stroke-linecap","stroke-linejoin","stroke-dasharray","stroke-dashoffset","stroke-miterlimit","visibility","overflow","font-size","font-family","font-weight","font-style","letter-spacing","word-spacing","text-decoration","text-anchor","color","opacity","display","mix-blend-mode","isolation","clip-path","mask","filter","marker","marker-start","marker-mid","marker-end","vector-effect","paint-order","stop-color","stop-opacity","color-interpolation","clip-rule","mask-type","flood-color","flood-opacity"];
const NAMED:&str="aliceblue:f0f8ff antiquewhite:faebd7 aqua:00ffff aquamarine:7fffd4 azure:f0ffff beige:f5f5dc bisque:ffe4c4 black:000000 blanchedalmond:ffebcd blue:0000ff blueviolet:8a2be2 brown:a52a2a burlywood:deb887 cadetblue:5f9ea0 chartreuse:7fff00 chocolate:d2691e coral:ff7f50 cornflowerblue:6495ed cornsilk:fff8dc crimson:dc143c cyan:00ffff darkblue:00008b darkcyan:008b8b darkgoldenrod:b8860b darkgray:a9a9a9 darkgreen:006400 darkgrey:a9a9a9 darkkhaki:bdb76b darkmagenta:8b008b darkolivegreen:556b2f darkorange:ff8c00 darkorchid:9932cc darkred:8b0000 darksalmon:e9967a darkseagreen:8fbc8f darkslateblue:483d8b darkslategray:2f4f4f darkslategrey:2f4f4f darkturquoise:00ced1 darkviolet:9400d3 deeppink:ff1493 deepskyblue:00bfff dimgray:696969 dimgrey:696969 dodgerblue:1e90ff firebrick:b22222 floralwhite:fffaf0 forestgreen:228b22 fuchsia:ff00ff gainsboro:dcdcdc ghostwhite:f8f8ff gold:ffd700 goldenrod:daa520 gray:808080 green:008000 greenyellow:adff2f grey:808080 honeydew:f0fff0 hotpink:ff69b4 indianred:cd5c5c indigo:4b0082 ivory:fffff0 khaki:f0e68c lavender:e6e6fa lavenderblush:fff0f5 lawngreen:7cfc00 lemonchiffon:fffacd lightblue:add8e6 lightcoral:f08080 lightcyan:e0ffff lightgoldenrodyellow:fafad2 lightgray:d3d3d3 lightgreen:90ee90 lightgrey:d3d3d3 lightpink:ffb6c1 lightsalmon:ffa07a lightseagreen:20b2aa lightskyblue:87cefa lightslategray:778899 lightslategrey:778899 lightsteelblue:b0c4de lightyellow:ffffe0 lime:00ff00 limegreen:32cd32 linen:faf0e6 magenta:ff00ff maroon:800000 mediumaquamarine:66cdaa mediumblue:0000cd mediumorchid:ba55d3 mediumpurple:9370db mediumseagreen:3cb371 mediumslateblue:7b68ee mediumspringgreen:00fa9a mediumturquoise:48d1cc mediumvioletred:c71585 midnightblue:191970 mintcream:f5fffa mistyrose:ffe4e1 moccasin:ffe4b5 navajowhite:ffdead navy:000080 oldlace:fdf5e6 olive:808000 olivedrab:6b8e23 orange:ffa500 orangered:ff4500 orchid:da70d6 palegoldenrod:eee8aa palegreen:98fb98 paleturquoise:afeeee palevioletred:db7093 papayawhip:ffefd5 peachpuff:ffdab9 peru:cd853f pink:ffc0cb plum:dda0dd powderblue:b0e0e6 purple:800080 rebeccapurple:663399 red:ff0000 rosybrown:bc8f8f royalblue:4169e1 saddlebrown:8b4513 salmon:fa8072 sandybrown:f4a460 seagreen:2e8b57 seashell:fff5ee sienna:a0522d silver:c0c0c0 skyblue:87ceeb slateblue:6a5acd slategray:708090 slategrey:708090 snow:fffafa springgreen:00ff7f steelblue:4682b4 tan:d2b48c teal:008080 thistle:d8bfd8 tomato:ff6347 turquoise:40e0d0 violet:ee82ee wheat:f5deb3 white:ffffff whitesmoke:f5f5f5 yellow:ffff00 yellowgreen:9acd32";
/// 🧩️ `key:value` pairs; semicolons inside quotes or parentheses belong to the value.
pub fn svg_declarations(text:&str)->Vec<(String,String,bool)> {
    let mut parts=vec![String::new()];let (mut quote,mut depth)=(None,0usize);
    for ch in text.chars() {
        match quote {Some(mark)=>if ch==mark{quote=None;},None=>match ch {'"'|'\''=>quote=Some(ch),'('=>depth+=1,')'=>depth=depth.saturating_sub(1),';' if depth==0=>{parts.push(String::new());continue;},_=>{}}}
        parts.last_mut().unwrap().push(ch);
    }
    parts.iter().filter_map(|part|{
        let (key,value)=part.split_once(':')?;let (mut value,mut important)=(value.trim(),false);
        if let Some((head,tail))=value.rsplit_once('!'){if tail.trim().eq_ignore_ascii_case("important"){value=head.trim_end();important=true;}}
        let key=key.trim().to_ascii_lowercase();
        (!key.is_empty()&&!value.is_empty()).then(||(key,value.to_owned(),important))
    }).collect()
}
fn without_comments(css:&str)->String {
    let mut result=String::new();let mut rest=css;
    while let Some(open)=rest.find("/*"){result.push_str(&rest[..open]);rest=match rest[open+2..].find("*/"){Some(close)=>&rest[open+2+close+2..],None=>""};}
    result.push_str(rest);result.replace("<!--","").replace("-->","")
}
fn name_prefix(source:&str)->(&str,&str) {
    let end=source.find(|ch:char|!(ch.is_ascii_alphanumeric()||ch=='_'||ch=='-')).unwrap_or(source.len());source.split_at(end)
}
fn attribute_test(source:&str)->Option<((String,String,String),&str)> {
    let (name,rest)=name_prefix(source.trim_start());
    if !name.starts_with(|ch:char|ch.is_ascii_alphabetic()||ch=='_'){return None;}
    let rest=rest.trim_start();
    if let Some(rest)=rest.strip_prefix(']'){return Some(((name.into(),String::new(),String::new()),rest));}
    let operator=["=","~=","|=","^=","$=","*="].into_iter().find(|operator|rest.starts_with(operator))?;
    let rest=rest[operator.len()..].trim_start();
    let (value,rest)=match rest.chars().next()? {
        quote@('"'|'\'')=>rest[1..].split_once(quote)?,
        _=>{let split=name_prefix(rest);if split.0.is_empty(){return None;}split}
    };
    Some(((name.into(),operator.into(),value.into()),rest.trim_start().strip_prefix(']')?))
}
/// 🧬️ One complex selector: compounds of type, universal, class, id and attribute tests joined by ` `, `>`, `+` or `~`; `None` for anything else.
fn selector(source:&str)->Option<(Vec<Compound>,Vec<char>,usize)> {
    let mut rest=source.trim();let (mut compounds,mut combinators,mut weight)=(Vec::new(),Vec::new(),0usize);
    let mut open:Option<(Compound,usize)>=None;
    while let Some(next)=rest.chars().next() {
        if next.is_ascii_whitespace()||matches!(next,'>'|'+'|'~') {
            let trimmed=rest.trim_start();
            let (sign,after)=match trimmed.chars().next(){Some(sign@('>'|'+'|'~'))=>(sign,trimmed[1..].trim_start()),_=>(' ',trimmed)};
            if compounds.len()+1>=SELECTOR_PARTS{return None;}
            compounds.push(open.take()?.0);combinators.push(sign);rest=after;continue;
        }
        let starts=open.is_none();
        let (compound,parts)=open.get_or_insert_with(||(Compound {tag:None,ids:Vec::new(),classes:Vec::new(),attributes:Vec::new()},0));
        *parts+=1;if *parts>SELECTOR_PARTS{return None;}
        match next {
            '*'=>{if !starts{return None;}rest=&rest[1..];}
            '.'|'#'=>{
                let (name,after)=name_prefix(&rest[1..]);if name.is_empty(){return None;}
                if next=='#'{compound.ids.push(name.into());weight+=1_000_000;}else{compound.classes.push(name.into());weight+=1_000;}
                rest=after;
            }
            '['=>{let (test,after)=attribute_test(&rest[1..])?;compound.attributes.push(test);weight+=1_000;rest=after;}
            _=>{
                let (name,after)=name_prefix(rest);
                if !starts||!next.is_ascii_alphabetic()&&next!='_'{return None;}
                compound.tag=Some(name.into());weight+=1;rest=after;
            }
        }
    }
    compounds.push(open?.0);
    Some((compounds,combinators,weight))
}
fn selector_list(head:&str)->Vec<&str> {
    let (mut parts,mut start,mut quote,mut bracket)=(Vec::new(),0usize,None,false);
    for (at,ch) in head.char_indices() {
        match quote {
            Some(mark)=>if ch==mark{quote=None;},
            None=>match ch {'"'|'\''=>quote=Some(ch),'['=>bracket=true,']'=>bracket=false,',' if !bracket=>{parts.push(&head[start..at]);start=at+1;},_=>{}}
        }
    }
    parts.push(&head[start..]);parts
}
/// 📐️ Selector lists with combinators, compounds and attribute tests; at-rules, pseudo-classes and pseudo-elements are reported through `refused`.
pub fn svg_stylesheet(css:&str,refused:&mut dyn FnMut())->Result<Vec<SvgRule>,String> {
    if css.len()>CSS_BYTES{return Err("drawing.import.svg-stylesheet-exceeds-the-size-limit".into());}
    let source=without_comments(css);let mut rules=Vec::new();let mut at=0;
    while at<source.len() {
        let open=source[at..].find('{').map(|open|at+open);let semicolon=source[at..].find(';').map(|end|at+end);
        let head=source[at..open.unwrap_or(source.len())].trim();
        if head.starts_with('@'){if let Some(end)=semicolon.filter(|end|open.is_none_or(|open|*end<open)){refused();at=end+1;continue;}}
        let Some(open)=open else{break;};
        let (mut depth,mut end)=(1usize,open+1);
        while end<source.len()&&depth>0 {match source.as_bytes()[end]{b'{'=>depth+=1,b'}'=>depth-=1,_=>{}}end+=1;}
        let body=&source[open+1..if depth>0{end}else{end-1}];at=end;
        if head.starts_with('@'){refused();continue;}
        let declarations=svg_declarations(body);
        for part in selector_list(head) {
            let Some((compounds,combinators,weight))=selector(part) else{refused();continue;};
            rules.push(SvgRule {compounds,combinators,weight,declarations:declarations.clone()});
            if rules.len()>CSS_RULES{return Err("drawing.import.svg-stylesheet-declares-too-many-rules".into());}
        }
    }
    rules.sort_by_key(|rule|rule.weight);Ok(rules)
}
fn satisfies<E:SvgElement>(element:E,compound:&Compound)->bool {
    if compound.tag.as_deref().is_some_and(|tag|tag!=element.tag()){return false;}
    if !compound.ids.is_empty(){let id=element.attribute("id");if compound.ids.iter().any(|wanted|id.as_deref()!=Some(wanted)){return false;}}
    if !compound.classes.is_empty(){
        let names=element.attribute("class").unwrap_or_default();
        if compound.classes.iter().any(|wanted|!names.split_ascii_whitespace().any(|name|name==wanted)){return false;}
    }
    compound.attributes.iter().all(|(name,operator,value)|{
        let Some(actual)=element.attribute(name) else{return false;};
        match operator.as_str() {
            ""=>true,
            "="=>actual==*value,
            "~="=>actual.split_ascii_whitespace().any(|word|word==value),
            "|="=>actual==*value||actual.strip_prefix(value.as_str()).is_some_and(|rest|rest.starts_with('-')),
            "^="=>!value.is_empty()&&actual.starts_with(value.as_str()),
            "$="=>!value.is_empty()&&actual.ends_with(value.as_str()),
            _=>!value.is_empty()&&actual.contains(value.as_str()),
        }
    })
}
/// 🧭️ Matches right to left; remembered failures keep backtracking linear in ancestors times compounds.
fn selects<E:SvgElement>(element:E,rule:&SvgRule,index:usize,failed:&mut HashSet<(E,usize)>)->bool {
    if failed.contains(&(element,index)){return false;}
    if satisfies(element,&rule.compounds[index]) {
        if index==0{return true;}
        let combinator=rule.combinators[index-1];
        let step=|node:E|if matches!(combinator,' '|'>'){node.parent()}else{node.previous()};
        let mut next=step(element);
        while let Some(node)=next {
            if selects(node,rule,index-1,failed){return true;}
            next=if matches!(combinator,'>'|'+'){None}else{step(node)};
        }
    }
    failed.insert((element,index));false
}
/// 🪜️ The declared properties of one element: attributes, stylesheet rules by specificity and order, the inline style, then the `!important` ones in the same order.
pub fn svg_declared_style<E:SvgElement>(element:E,rules:&[SvgRule])->SvgStyle {
    let mut style=SvgStyle::new();
    for key in SVG_PRESENTATION {if let Some(value)=element.attribute(key){style.insert((*key).into(),value.trim().into());}}
    let mut failed=HashSet::new();let mut declared=Vec::new();
    for rule in rules {failed.clear();if selects(element,rule,rule.compounds.len()-1,&mut failed){declared.extend(rule.declarations.iter().cloned());}}
    declared.extend(svg_declarations(&element.attribute("style").unwrap_or_default()));
    for wanted in [false,true] {for (key,value,important) in &declared {if *important==wanted{style.insert(key.clone(),value.clone());}}}
    style
}
/// 🔢️ A finite decimal number.
pub fn svg_number(source:&str)->Option<f64> {
    let text=source.trim();
    if !text.chars().all(|ch|ch.is_ascii_digit()||matches!(ch,'+'|'-'|'.'|'e'|'E')){return None;}
    text.parse::<f64>().ok().filter(|value|value.is_finite())
}
/// 🔢️ A number or percentage, as the fraction opacity and stop offsets take.
pub fn svg_fraction(source:&str)->Option<f64> {
    let text=source.trim();
    let value=match text.strip_suffix('%'){Some(text)=>svg_number(text)?/100.0,None=>svg_number(text)?};
    Some(value.clamp(0.0,1.0))
}
/// 🌈️ Hex, named, `rgb()`/`rgba()`, `hsl()`/`hsla()` and `transparent`; `alpha` multiplies the colour's own opacity.
pub fn svg_color(source:&str,alpha:f64)->Option<[f64;4]> {
    let mut text=source.trim().to_ascii_lowercase();
    if let Some(at)=text.find(" icc-color("){text.truncate(at);}
    let text=text.trim();
    if text=="transparent"{return Some([0.0;4]);}
    let hex=text.strip_prefix('#').or_else(||NAMED.split(' ').filter_map(|entry|entry.split_once(':')).find(|(name,_)|*name==text).map(|(_,hex)|hex));
    if let Some(hex)=hex {
        if ![3,4,6,8].contains(&hex.len())||!hex.bytes().all(|byte|byte.is_ascii_hexdigit()){return None;}
        let full=if hex.len()<5{hex.chars().flat_map(|ch|[ch,ch]).collect::<String>()}else{hex.to_owned()};
        let channel=|offset:usize|u8::from_str_radix(&full[offset..offset+2],16).map(|value|f64::from(value)/255.0).ok();
        return Some([channel(0)?,channel(2)?,channel(4)?,alpha*if full.len()==8{channel(6)?}else{1.0}]);
    }
    let (name,body)=text.strip_suffix(')')?.split_once('(')?;
    if !["rgb","rgba","hsl","hsla"].contains(&name){return None;}
    let values=body.split(|ch:char|ch.is_ascii_whitespace()||ch==','||ch=='/').filter(|value|!value.is_empty()).collect::<Vec<_>>();
    if values.len()!=3&&values.len()!=4{return None;}
    let opacity=match values.get(3){Some(value)=>svg_fraction(value)?,None=>1.0};
    if name.starts_with("rgb") {
        let channel=|value:&str|Some(match value.strip_suffix('%'){Some(value)=>svg_number(value)?/100.0,None=>svg_number(value)?/255.0}.clamp(0.0,1.0));
        return Some([channel(values[0])?,channel(values[1])?,channel(values[2])?,alpha*opacity]);
    }
    let (number,period)=if let Some(value)=values[0].strip_suffix("grad"){(value,400.0)}else if let Some(value)=values[0].strip_suffix("deg"){(value,360.0)}else if let Some(value)=values[0].strip_suffix("rad"){(value,2.0*std::f64::consts::PI)}else if let Some(value)=values[0].strip_suffix("turn"){(value,1.0)}else{(values[0],360.0)};
    let degrees=svg_number(number)?.rem_euclid(period)*360.0/period;
    let percent=|value:&str|value.ends_with('%').then(||svg_fraction(value)).flatten();
    let (saturation,lightness)=(percent(values[1])?,percent(values[2])?);
    let hue=degrees.rem_euclid(360.0);let chroma=saturation*lightness.min(1.0-lightness);
    let channel=|n:f64|{let k=(n+hue/30.0)%12.0;(lightness-chroma*(k-3.0).min(9.0-k).min(1.0).max(-1.0)).clamp(0.0,1.0)};
    Some([channel(0.0),channel(8.0),channel(4.0),alpha*opacity])
}
/// 📏️ A length in user units; percentages resolve against `reference`, `em` and `ex` against `font_size`.
pub fn svg_length(source:&str,reference:f64,font_size:f64)->Option<f64> {
    let text=source.trim();let lower=text.to_ascii_lowercase();
    let (suffix,factor)=[("%",reference/100.0),("px",1.0),("pt",96.0/72.0),("pc",16.0),("mm",96.0/25.4),("cm",96.0/2.54),("in",96.0),("em",font_size),("ex",font_size/2.0),("q",96.0/101.6)].into_iter().find(|(suffix,_)|lower.ends_with(suffix)).unwrap_or(("",1.0));
    Some(svg_number(&text[..text.len()-suffix.len()])?*factor).filter(|value|value.is_finite())
}
