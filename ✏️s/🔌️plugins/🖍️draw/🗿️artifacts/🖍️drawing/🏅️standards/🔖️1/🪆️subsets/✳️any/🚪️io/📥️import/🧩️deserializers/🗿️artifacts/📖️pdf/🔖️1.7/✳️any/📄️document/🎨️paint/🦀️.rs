//! 🎨️ PDF colour spaces, functions and shading stops (ISO 32000-1 §7.10, §8.6, §8.7) as device RGB; twin of `🟦️.ts`.
use crate::deserializers::artifacts::pdf::v1_7::any::document::program::{PdfFunction,PdfShade,PdfSpace,FUNCTION_ARRAY};

const DEPTH:usize=8;
const SAMPLES:usize=17;
const MAXIMUM_COMPONENTS:usize=32;
const MAXIMUM_INPUTS:usize=4;
/// ⛽️ Function nodes one colour may evaluate, and one shading for all its stops.
pub const COLOUR_WORK:usize=4_096;
const SHADING_WORK:usize=65_536;

fn unit(value:f64)->f64 {if value.is_nan() {0.0} else {value.clamp(0.0,1.0)}}
fn interpolate(x:f64,from:[f64;2],to:[f64;2])->f64 {
    if from[1]==from[0] {to[0]} else {to[0]+(x-from[0])*(to[1]-to[0])/(from[1]-from[0])}
}
fn pair(values:&[f64],at:usize,fallback:[f64;2])->[f64;2] {
    match (values.get(2*at),values.get(2*at+1)) {(Some(low),Some(high))=>[*low,*high],_=>fallback}
}
fn clip(value:f64,limits:[f64;2])->f64 {value.max(limits[0]).min(limits[1])}

/// 🔢️ The number of colour operands a space takes.
pub fn components(space:&PdfSpace)->usize {
    match space.family.as_str() {
        "rgb"|"calrgb"|"lab"=>3,
        "cmyk"=>4,
        "icc"|"devicen"=>(space.components as usize).clamp(1,MAXIMUM_COMPONENTS),
        "pattern"=>space.base.as_deref().map_or(0,|base|if base.family=="pattern" {0} else {components(base)}),
        _=>1,
    }
}

/// 🌱️ The colour a space starts with after `cs`/`CS`.
pub fn initial(space:&PdfSpace)->Vec<f64> {
    match (space.family.as_str(),components(space)) {
        ("cmyk",_)|("icc",4)=>vec![0.0,0.0,0.0,1.0],
        ("separation"|"devicen",count)=>vec![1.0;count],
        (_,count)=>vec![0.0;count],
    }
}

fn cmyk(c:f64,m:f64,y:f64,k:f64)->[f64;3] {[1.0-unit(c+k),1.0-unit(m+k),1.0-unit(y+k)]}

fn gamma(linear:f64)->f64 {unit(if linear<=0.003_130_8 {12.92*linear} else {1.055*linear.max(0.0).powf(1.0/2.4)-0.055})}

fn lab(space:&PdfSpace,values:&[f64])->[f64;3] {
    let (l,a,b)=(clip(values[0],[0.0,100.0]),clip(values[1],pair(&space.range,0,[-100.0,100.0])),clip(values[2],pair(&space.range,1,[-100.0,100.0])));
    let m=(l+16.0)/116.0;
    let g=|x:f64|if x>=6.0/29.0 {x*x*x} else {108.0/841.0*(x-4.0/29.0)};
    let (x,y,z)=(0.950_47*g(m+a/500.0),g(m),1.088_83*g(m-b/200.0));
    [gamma(3.240_454_2*x-1.537_138_5*y-0.498_531_4*z),gamma(-0.969_266*x+1.876_010_8*y+0.041_556*z),gamma(0.055_643_4*x-0.204_025_9*y+1.057_225_2*z)]
}

fn resolve(space:&PdfSpace,values:&[f64],depth:usize,work:&mut usize)->Option<[f64;3]> {
    if depth>DEPTH || values.len()<components(space) || values.is_empty() {return None;}
    match (space.family.as_str(),components(space)) {
        ("gray"|"calgray",_)|("icc",1)=>Some([unit(values[0]);3]),
        ("rgb"|"calrgb",_)|("icc",3)=>Some([unit(values[0]),unit(values[1]),unit(values[2])]),
        ("cmyk",_)|("icc",4)=>Some(cmyk(values[0],values[1],values[2],values[3])),
        ("lab",_)=>Some(lab(space,values)),
        ("indexed",_)=>{
            let base=space.base.as_deref()?;
            let count=components(base);
            if count==0 || matches!(base.family.as_str(),"indexed"|"pattern") {return None;}
            let index=(values[0].round().max(0.0) as usize).min(space.hival as usize);
            let bytes=space.lookup.get(index*count..(index+1)*count)?;
            let entry=bytes.iter().enumerate().map(|(channel,byte)|{
                let range=match (base.family.as_str(),channel) {("lab",0)=>[0.0,100.0],("lab",_)=>pair(&base.range,channel-1,[-100.0,100.0]),_=>[0.0,1.0]};
                interpolate(f64::from(*byte),[0.0,255.0],range)
            }).collect::<Vec<_>>();
            resolve(base,&entry,depth+1,work)
        }
        ("separation"|"devicen",count)=>resolve(space.alternate.as_deref()?,&function(space.tint.as_ref()?,&values[..count],0,work)?,depth+1,work),
        _=>None,
    }
}

/// 🌈️ One colour as device RGB; `None` when the space or its tint function cannot be evaluated.
pub fn rgb(space:&PdfSpace,values:&[f64])->Option<[f64;3]> {resolve(space,values,0,&mut {COLOUR_WORK})}
/// ⛽️ As [`rgb`], charging the function nodes it evaluates to `work`.
pub fn rgb_within(space:&PdfSpace,values:&[f64],work:&mut usize)->Option<[f64;3]> {
    let granted=(*work).min(COLOUR_WORK);
    let mut left=granted;
    let found=resolve(space,values,0,&mut left);
    *work-=granted-left;
    found
}

fn function(spec:&PdfFunction,inputs:&[f64],depth:usize,work:&mut usize)->Option<Vec<f64>> {
    if depth>DEPTH || inputs.is_empty() {return None;}
    *work=work.checked_sub(1)?;
    let clipped=inputs.iter().enumerate().map(|(at,x)|clip(*x,pair(&spec.domain,at,[0.0,1.0]))).collect::<Vec<_>>();
    let mut outputs=match spec.kind {
        0=>sampled(spec,&clipped)?,
        2=>{
            let (low,high)=(if spec.c0.is_empty() {vec![0.0]} else {spec.c0.clone()},if spec.c1.is_empty() {vec![1.0]} else {spec.c1.clone()});
            if low.len()!=high.len() || low.len()>MAXIMUM_COMPONENTS {return None;}
            let power=clipped[0].powf(spec.n);
            low.iter().zip(&high).map(|(a,b)|a+power*(b-a)).collect()
        }
        3=>{
            if spec.functions.is_empty() || spec.bounds.len()+1!=spec.functions.len() {return None;}
            let x=clipped[0];
            let at=spec.bounds.iter().position(|bound|x<*bound).unwrap_or(spec.bounds.len());
            let domain=pair(&spec.domain,0,[0.0,1.0]);
            let interval=[if at==0 {domain[0]} else {spec.bounds[at-1]},spec.bounds.get(at).copied().unwrap_or(domain[1])];
            function(&spec.functions[at],&[interpolate(x,interval,pair(&spec.encode,at,[0.0,1.0]))],depth+1,work)?
        }
        FUNCTION_ARRAY=>{
            if spec.functions.len()>MAXIMUM_COMPONENTS {return None;}
            let mut all=Vec::new();
            for child in &spec.functions {all.push(*function(child,inputs,depth+1,work)?.first()?);}
            all
        }
        _=>return None,
    };
    if outputs.iter().any(|value|!value.is_finite()) {return None;}
    for (at,value) in outputs.iter_mut().enumerate() {
        if spec.range.len()>=2*(at+1) {*value=clip(*value,pair(&spec.range,at,[0.0,1.0]));}
    }
    Some(outputs)
}

fn sampled(spec:&PdfFunction,inputs:&[f64])->Option<Vec<f64>> {
    let (m,n)=(spec.size.len(),spec.range.len()/2);
    if m==0 || m>MAXIMUM_INPUTS || m>inputs.len() || n==0 || n>MAXIMUM_COMPONENTS || !(1..=32).contains(&spec.bits) || spec.size.contains(&0) {return None;}
    let mut at=Vec::with_capacity(m);
    for (i,size) in spec.size.iter().enumerate() {
        let last=f64::from(size-1);
        at.push(clip(interpolate(inputs[i],pair(&spec.domain,i,[0.0,1.0]),pair(&spec.encode,i,[0.0,last])),[0.0,last]));
    }
    let maximum=2f64.powi(spec.bits as i32)-1.0;
    let mut outputs=vec![0.0;n];
    for corner in 0..1usize<<m {
        let (mut weight,mut offset,mut stride)=(1.0,0usize,1usize);
        for (i,position) in at.iter().enumerate() {
            let floor=position.floor();
            let upper=corner>>i&1==1;
            let part=position-floor;
            weight*=if upper {part} else {1.0-part};
            let index=(floor as usize+usize::from(upper)).min(spec.size[i] as usize-1);
            offset=offset.checked_add(index.checked_mul(stride)?)?;
            stride=stride.checked_mul(spec.size[i] as usize)?;
        }
        if weight==0.0 {continue;}
        for (j,output) in outputs.iter_mut().enumerate() {
            *output+=weight*f64::from(*spec.samples.get(offset.checked_mul(n)?.checked_add(j)?)?);
        }
    }
    Some(outputs.iter().enumerate().map(|(j,value)|interpolate(*value,[0.0,maximum],pair(&spec.decode,j,pair(&spec.range,j,[0.0,1.0])))).collect())
}

/// 🧮️ Evaluates a type 0, 2, 3 or array function.
pub fn evaluate(spec:&PdfFunction,inputs:&[f64])->Option<Vec<f64>> {function(spec,inputs,0,&mut {COLOUR_WORK})}

fn linear(spec:&PdfFunction)->bool {
    match spec.kind {2=>spec.n==1.0,FUNCTION_ARRAY=>spec.functions.iter().all(|child|child.kind==2&&child.n==1.0),_=>false}
}

fn samples_of(spec:&PdfFunction,from:f64,to:f64,depth:usize,work:&mut usize)->Option<Vec<(f64,Vec<f64>)>> {
    if depth>DEPTH {return None;}
    *work=work.checked_sub(1)?;
    let at=|s:f64,work:&mut usize|function(spec,&[from+s*(to-from)],0,work).map(|value|(s,value));
    if linear(spec) {return Some(vec![at(0.0,work)?,at(1.0,work)?]);}
    if spec.kind==3 && !spec.functions.is_empty() && spec.bounds.len()+1==spec.functions.len() && from!=to {
        let domain=pair(&spec.domain,0,[0.0,1.0]);
        let mut edges=vec![domain[0]];
        edges.extend(&spec.bounds);
        edges.push(domain[1]);
        let mut order=(0..spec.functions.len()).collect::<Vec<_>>();
        if to<from {order.reverse();}
        let mut stops=Vec::new();
        for index in order {
            let interval=[edges[index],edges[index+1]];
            let (low,high)=(interval[0].max(from.min(to)),interval[1].min(from.max(to)));
            if high<=low {continue;}
            let (start,end)=if to>=from {(low,high)} else {(high,low)};
            let encode=pair(&spec.encode,index,[0.0,1.0]);
            let child=samples_of(&spec.functions[index],interpolate(start,interval,encode),interpolate(end,interval,encode),depth+1,work)?;
            let (first,last)=((start-from)/(to-from),(end-from)/(to-from));
            stops.extend(child.into_iter().map(|(s,value)|(first+s*(last-first),value)));
            if stops.len()>4*SAMPLES*SAMPLES {return None;}
        }
        return (!stops.is_empty()).then_some(stops);
    }
    (0..SAMPLES).map(|index|at(index as f64/(SAMPLES-1) as f64,work)).collect()
}

/// 🚦️ The colour stops of an axial or radial shading over its domain, offsets 0 to 1.
pub fn shading_stops(shade:&PdfShade)->Option<Vec<(f64,[f64;3])>> {
    let domain=pair(&shade.domain,0,[0.0,1.0]);
    samples_of(shade.function.as_ref()?,domain[0],domain[1],0,&mut {SHADING_WORK})?.into_iter().map(|(offset,value)|Some((unit(offset),rgb(&shade.color_space,&value)?))).collect()
}
