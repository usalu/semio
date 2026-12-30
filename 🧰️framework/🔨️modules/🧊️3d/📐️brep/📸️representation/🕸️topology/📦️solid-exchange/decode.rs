//! 📥️ Strict bounded version 2 JSON decoding for the supported analytic materialization subset.
use super::*;
use semio_framework_pack_json::{JsonMemberPolicy,Value};

/// 🚫️ Refusal to decode or materialize an exchange document.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum DecodeError { Size, Json, Cancelled, Shape, Unsupported, Topology(ExchangeError) }

fn fields<'a>(v:&'a Value, names:&[&str])->Result<&'a semio_framework_pack_json::Object,DecodeError> {
    let o=v.as_object().ok_or(DecodeError::Shape)?;
    if o.len()!=names.len() || names.iter().any(|name|o.get(name).is_none()) {return Err(DecodeError::Shape)} Ok(o)
}
fn member<'a>(o:&'a semio_framework_pack_json::Object,key:&str)->Result<&'a Value,DecodeError> {o.get(key).ok_or(DecodeError::Shape)}
fn array(v:&Value)->Result<&[Value],DecodeError> {let a=v.as_array().ok_or(DecodeError::Shape)?; if a.len()>MAX_ITEMS {return Err(DecodeError::Size)} Ok(a)}
fn number(v:&Value)->Result<f64,DecodeError> {let n=v.as_f64().ok_or(DecodeError::Shape)?; if !n.is_finite() {return Err(DecodeError::Shape)} Ok(n)}
fn index(v:&Value)->Result<usize,DecodeError> {usize::try_from(v.as_u64().ok_or(DecodeError::Shape)?).map_err(|_|DecodeError::Shape)}
fn boolean(v:&Value)->Result<bool,DecodeError> {v.as_bool().ok_or(DecodeError::Shape)}
fn label(v:&Value)->Result<PersistentLabel,DecodeError> {let s=v.as_str().ok_or(DecodeError::Shape)?; if s.is_empty() || s.len()>20 || (s.len()>1 && s.starts_with('0')) || !s.bytes().all(|c|c.is_ascii_digit()) {return Err(DecodeError::Shape)} Ok(PersistentLabel(s.parse().map_err(|_|DecodeError::Shape)?))}
fn vector<const N:usize>(v:&Value)->Result<[f64;N],DecodeError> {let a=array(v)?; if a.len()!=N {return Err(DecodeError::Shape)} let mut out=[0.0;N]; for (dst,src) in out.iter_mut().zip(a) {*dst=number(src)?} Ok(out)}
fn range(v:&Value)->Result<(f64,f64),DecodeError> {let [a,b]=vector(v)?; Ok((a,b))}
fn p3(v:&Value)->Result<Pnt3,DecodeError> {let [x,y,z]=vector(v)?; Ok(Pnt3::new(x,y,z))}
fn v3(v:&Value)->Result<Vec3,DecodeError> {let [x,y,z]=vector(v)?; Ok(Vec3::new(x,y,z))}
fn p2(v:&Value)->Result<Pnt2,DecodeError> {let [x,y]=vector(v)?; Ok(Pnt2::new(x,y))}
fn v2(v:&Value)->Result<Vec2,DecodeError> {let [x,y]=vector(v)?; Ok(Vec2::new(x,y))}
fn indices(v:&Value)->Result<Vec<usize>,DecodeError> {array(v)?.iter().map(index).collect()}
fn records<T>(v:&Value,f:impl Fn(&Value)->Result<T,DecodeError>)->Result<Vec<T>,DecodeError> {array(v)?.iter().map(f).collect()}
fn vertex(v:&Value)->Result<Vertex,DecodeError> {let o=fields(v,&["position","tolerance","label"])?; Ok(Vertex{position:p3(member(o,"position")?)?,tol:Tol(number(member(o,"tolerance")?)?),label:label(member(o,"label")?)?})}
fn frame(v:&Value)->Result<Frame3,DecodeError> {let f=fields(v,&["origin","x","y","z"])?; Ok(Frame3{origin:p3(member(f,"origin")?)?,x:v3(member(f,"x")?)?,y:v3(member(f,"y")?)?,z:v3(member(f,"z")?)?})}
fn curve3(v:&Value)->Result<Curve3,DecodeError> {match v.get("kind").and_then(Value::as_str) {
    Some("line")=>{let o=fields(v,&["kind","origin","direction"])?; Ok(Curve3::Line{origin:p3(member(o,"origin")?)?,dir:v3(member(o,"direction")?)?})},
    Some("circle")=>{let o=fields(v,&["kind","frame","radius"])?; Ok(Curve3::Circle{frame:frame(member(o,"frame")?)?,radius:number(member(o,"radius")?)?})},
    _=>Err(DecodeError::Unsupported)
}}
fn curve2(v:&Value)->Result<Curve2,DecodeError> {match v.get("kind").and_then(Value::as_str) {
    Some("line")=>{let o=fields(v,&["kind","origin","direction"])?; Ok(Curve2::Line{origin:p2(member(o,"origin")?)?,dir:v2(member(o,"direction")?)?})},
    Some("circle")=>{let o=fields(v,&["kind","center","radius"])?; Ok(Curve2::Circle{center:p2(member(o,"center")?)?,radius:number(member(o,"radius")?)?})},
    _=>Err(DecodeError::Unsupported)
}}
fn surface(v:&Value)->Result<Surface,DecodeError> {match v.get("kind").and_then(Value::as_str) {
    Some("plane")=>{let o=fields(v,&["kind","frame"])?; Ok(Surface::Plane{frame:frame(member(o,"frame")?)?})},
    Some("cone")=>{let o=fields(v,&["kind","frame","halfAngle"])?; Ok(Surface::Cone{frame:frame(member(o,"frame")?)?,half_angle:number(member(o,"halfAngle")?)?})},
    Some("torus")=>{let o=fields(v,&["kind","frame","majorRadius","minorRadius"])?; Ok(Surface::Torus{frame:frame(member(o,"frame")?)?,major_radius:number(member(o,"majorRadius")?)?,minor_radius:number(member(o,"minorRadius")?)?})},
    Some("sphere")=>{let o=fields(v,&["kind","frame","radius"])?; Ok(Surface::Sphere{frame:frame(member(o,"frame")?)?,radius:number(member(o,"radius")?)?})},
    Some("cylinder")=>{let o=fields(v,&["kind","frame","radius"])?; Ok(Surface::Cylinder{frame:frame(member(o,"frame")?)?,radius:number(member(o,"radius")?)?})},
    _=>Err(DecodeError::Unsupported)
}}
fn edge(v:&Value)->Result<ExchangeEdge,DecodeError> {let collapsed=match v.get("kind") {None=>false,Some(x) if x.as_str()==Some("collapsed")=>true,_=>return Err(DecodeError::Unsupported)}; let o=fields(v,if collapsed {&["kind","curve","range","start","end","tolerance","label"]} else {&["curve","range","start","end","tolerance","label"]})?; Ok(ExchangeEdge{collapsed,curve:index(member(o,"curve")?)?,range:range(member(o,"range")?)?,start:index(member(o,"start")?)?,end:index(member(o,"end")?)?,tol:Tol(number(member(o,"tolerance")?)?),label:label(member(o,"label")?)?})}
fn coedge(v:&Value)->Result<ExchangeCoedge,DecodeError> {let o=fields(v,&["edge","forward","pcurve","range"])?; Ok(ExchangeCoedge{edge:index(member(o,"edge")?)?,forward:boolean(member(o,"forward")?)?,pcurve:index(member(o,"pcurve")?)?,range:range(member(o,"range")?)?})}
fn ring(v:&Value)->Result<Vec<ExchangeCoedge>,DecodeError> {let o=fields(v,&["coedges"])?; records(member(o,"coedges")?,coedge)}
fn face(v:&Value)->Result<ExchangeFace,DecodeError> {let o=fields(v,&["surface","outer","inners","flipped","tolerance","label"])?; Ok(ExchangeFace{surface:index(member(o,"surface")?)?,outer:index(member(o,"outer")?)?,inners:indices(member(o,"inners")?)?,flipped:boolean(member(o,"flipped")?)?,tol:Tol(number(member(o,"tolerance")?)?),label:label(member(o,"label")?)?})}
fn shell(v:&Value)->Result<ExchangeShell,DecodeError> {let o=fields(v,&["faces","label"])?; Ok(ExchangeShell{faces:indices(member(o,"faces")?)?,label:label(member(o,"label")?)?})}
fn solid(v:&Value)->Result<ExchangeSolid,DecodeError> {let o=fields(v,&["outer","inners","label"])?; Ok(ExchangeSolid{outer:index(member(o,"outer")?)?,inners:indices(member(o,"inners")?)?,label:label(member(o,"label")?)?})}

/// 📥️ Decodes bounded version 2 bytes into an uncertified native body.
pub fn decode_json(bytes:&[u8])->Result<UncertifiedExchangeBody,DecodeError> {decode_json_observing(bytes,&||false)}

/// 🛑️ Decodes with a cancellation probe, including between parser work slices.
pub fn decode_json_observing(bytes:&[u8],cancelled:&dyn Fn()->bool)->Result<UncertifiedExchangeBody,DecodeError> {
    if bytes.len()>262144 {return Err(DecodeError::Size)}
    let stopped=std::cell::Cell::new(false);
    let probe=|| {let stop=stopped.get() || cancelled(); stopped.set(stop); stop};
    if probe() {return Err(DecodeError::Cancelled)}
    let input=std::str::from_utf8(bytes).map_err(|_|DecodeError::Json)?;
    let v=semio_framework_pack_json::parse_observing(input,JsonMemberPolicy::Reject,&probe).map_err(|_|if stopped.get(){DecodeError::Cancelled}else{DecodeError::Json})?;
    if probe() {return Err(DecodeError::Cancelled)}
    let o=fields(&v,&["format","version","vertices","curves3","curves2","surfaces","edges","loops","faces","shells","solids"])?;
    if member(o,"format")?.as_str()!=Some("SEMIO_brep") || member(o,"version")?.as_u64()!=Some(2) {return Err(DecodeError::Unsupported)}
    let exchange=ExchangeTopology{vertices:records(member(o,"vertices")?,vertex)?,curves3:records(member(o,"curves3")?,curve3)?,curves2:records(member(o,"curves2")?,curve2)?,surfaces:records(member(o,"surfaces")?,surface)?,edges:records(member(o,"edges")?,edge)?,loops:records(member(o,"loops")?,ring)?,faces:records(member(o,"faces")?,face)?,shells:records(member(o,"shells")?,shell)?,solids:records(member(o,"solids")?,solid)?};
    if probe() {return Err(DecodeError::Cancelled)}
    exchange.materialize().map_err(DecodeError::Topology)
}
