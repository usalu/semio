//! 🧩 One bounded field turn from a retained dynamic record to the actual Canvas layer.

use semio_framework_job::RetainedCloneProgress;
use semio_framework_value::{DslValue, RetainedAllocationEffect, ValueError};
use semio_framework_value::retirement::controlled::ControlledRetirement;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CanvasLayerProjectionStep { Pending, Complete, Invalid, Unsupported }

/// 🧮 Holds only an index; input and output remain with their explicit owners.
pub struct CanvasLayerProjection { index: usize, seen: u32, group: usize, group_field: usize, group_seen: u8, in_groups: bool, group_active: bool, segment: usize, segment_field: usize, segment_seen: u16, in_segments: bool, segment_active: bool, clips: bool, clip_index: usize, clip_field: usize, clip_seen: u8, clip_active: bool, vector: Option<VectorKind>, vector_index: usize, nested: Option<NestedKind>, nested_field: usize, nested_seen: u16, nested_vector: Option<NestedVector>, nested_vector_index: usize, stops: bool, stop_index: usize, stop_field: usize, stop_seen: u8, stop_active: bool, gumball: bool, gumball_field: usize, gumball_seen: u8, gumball_sub: Option<GumballSub>, gumball_sub_field: usize, gumball_sub_seen: u8, gumball_vector: Option<GumballVector>, gumball_vector_index: usize, terminal: Option<CanvasLayerProjectionStep> }

#[derive(Clone, Copy)]
enum VectorKind { Points, Seams, Transform, Polygons }
#[derive(Clone, Copy)]
enum NestedKind { Image, Text, Stroke, Fill }
#[derive(Clone, Copy)]
enum NestedVector { StrokeColor, StrokeDash, FillColor, StopColor }
#[derive(Clone, Copy)]
enum GumballSub { Actions, Model, Config }
#[derive(Clone, Copy)]
enum GumballVector { Ids, Bodies }
enum Backing<T> { Denied, Failed, Ready(Vec<T>, usize) }
fn backing<T>(count: usize, effect: &mut RetainedAllocationEffect<'_>) -> Backing<T> {
    if count == 0 { return Backing::Ready(Vec::new(), 0); }
    let Ok(layout)=std::alloc::Layout::array::<T>(count) else { return Backing::Failed; };
    if effect.grant().maximum_capacity_bytes < layout.size() || effect.actual().is_some() { return Backing::Denied; }
    let pointer=unsafe { std::alloc::alloc(layout) }.cast::<T>();
    *effect.actual()=Some(if pointer.is_null(){0}else{layout.size()});
    if pointer.is_null() { return Backing::Failed; }
    Backing::Ready(unsafe { Vec::from_raw_parts(pointer,0,count) },layout.size())
}

fn optional_number(value: &DslValue) -> Result<Option<f64>, ()> { match value { DslValue::Null => Ok(None), DslValue::Number(number) => Ok(Some(number.as_f64())), _ => Err(()) } }
fn optional_bool(value: &DslValue) -> Result<Option<bool>, ()> { match value { DslValue::Null => Ok(None), DslValue::Bool(value) => Ok(Some(*value)), _ => Err(()) } }
fn optional_string(value: &mut DslValue) -> Result<Option<String>, ()> { match value { DslValue::Null => Ok(None), DslValue::String(value) => Ok(Some(std::mem::take(value))), _ => Err(()) } }
fn optional_pair(value: &DslValue) -> Result<Option<[f64; 2]>, ()> {
    match value { DslValue::Null => Ok(None), DslValue::Array(items) if items.len() == 2 => match (&items[0], &items[1]) { (DslValue::Number(x), DslValue::Number(y)) => Ok(Some([x.as_f64(), y.as_f64()])), _ => Err(()) }, _ => Err(()) }
}
fn rectangle(value: &DslValue) -> Result<Option<[f64; 4]>, ()> {
    match value { DslValue::Null => Ok(None), DslValue::Array(items) if items.len()==4 => { let mut out=[0.0;4]; for (slot,item) in out.iter_mut().zip(items) { *slot=match item { DslValue::Number(n)=>n.as_f64(),_=>return Err(()) }; } Ok(Some(out)) }, _=>Err(()) }
}
fn polygon(value: &DslValue) -> Result<[[f64; 2]; 4], ()> {
    let DslValue::Array(items)=value else{return Err(())};if items.len()!=4{return Err(())}let mut out=[[0.0;2];4];for (slot,item) in out.iter_mut().zip(items){*slot=optional_pair(item)?.ok_or(())?;}Ok(out)
}

impl CanvasLayerProjection {
    pub fn new() -> Self { Self { index: 0, seen: 0, group: 0, group_field: 0, group_seen: 0, in_groups: false, group_active: false, segment: 0, segment_field: 0, segment_seen: 0, in_segments: false, segment_active: false, clips: false, clip_index: 0, clip_field: 0, clip_seen: 0, clip_active: false, vector: None, vector_index: 0, nested: None, nested_field: 0, nested_seen: 0, nested_vector: None, nested_vector_index: 0, stops: false, stop_index: 0, stop_field: 0, stop_seen: 0, stop_active: false, gumball: false, gumball_field: 0, gumball_seen: 0, gumball_sub: None, gumball_sub_field: 0, gumball_sub_seen: 0, gumball_vector: None, gumball_vector_index: 0, terminal: None } }
    pub fn is_complete(&self) -> bool { self.terminal == Some(CanvasLayerProjectionStep::Complete) }

    pub fn new_target(effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(CanvasLayer, RetainedCloneProgress)>, ValueError> {
        let bytes = std::mem::size_of::<CanvasLayer>(); let grant = effect.grant();
        if grant.maximum_items == 0 || grant.maximum_copy_bytes < bytes || grant.maximum_depth == 0 || !effect.performed(1)? { return Ok(None); }
        let target = CanvasLayer { kind: String::new(), id: String::new(), name: String::new(), x: 0.0, y: 0.0, width: 0.0, height: 0.0, x0: None, y0: None, x1: None, y1: None, data_url: None, points: None, seams: None, role: None, utility: None, gumball: Default::default(), visible: None, opacity: None, blend_mode: None, groups: Vec::new(), selected: None, fill: None, stroke: None, image: None, text: None, segments: None, transform: None, clip_rect: None, clip_polygons: None, clip_paths: None, fill_rule: None };
        Ok(Some((target, RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })))
    }

    pub fn step(&mut self, source: &mut ControlledRetirement<DslValue>, target: &mut CanvasLayer, effect: &mut RetainedAllocationEffect<'_>) -> Result<(CanvasLayerProjectionStep, RetainedCloneProgress), ValueError> {
        use CanvasLayerProjectionStep::*;
        if let Some(result) = self.terminal { return Ok((result, Default::default())); }
        let bytes = std::mem::size_of::<Self>() + std::mem::size_of::<String>() + std::mem::size_of::<Option<bool>>() + std::mem::size_of::<CanvasGroup>() + std::mem::size_of::<crate::canvas2d_paint::ScenePathSegment>() + std::mem::size_of::<CanvasImageFieldJson>() + std::mem::size_of::<CanvasTextFieldJson>() + std::mem::size_of::<CanvasStrokeJson>() + std::mem::size_of::<CanvasFillJson>() + std::mem::size_of::<CanvasGradientStopJson>() + std::mem::size_of::<CanvasClipPathJson>() + std::mem::size_of::<GumballMeta>();
        let grant = effect.grant();
        if grant.maximum_items == 0 || grant.maximum_copy_bytes < bytes || grant.maximum_depth == 0 || !effect.performed(1)? { return Ok((Pending, Default::default())); }
        let mut progress = RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() };
        let Some(DslValue::Object(fields)) = source.original_mut() else { self.terminal = Some(Invalid); return Ok((Invalid, progress)); };
        let Some((key, value)) = fields.get_mut(self.index) else { self.terminal = Some(Complete); return Ok((Complete, progress)); };
        if self.gumball {
            let DslValue::Object(fields)=value else {self.terminal=Some(Invalid);return Ok((Invalid,progress));};
            let Some((name,value))=fields.get_mut(self.gumball_field) else {if self.gumball_seen & 201 != 201 {self.terminal=Some(Invalid);return Ok((Invalid,progress));}self.gumball=false;self.index+=1;self.seen|=2147483648;return Ok((Pending,progress));};
            let CanvasGumballValue::Valid(meta)=&mut target.gumball else {self.terminal=Some(Invalid);return Ok((Invalid,progress));};
            let bit=match name.as_str(){"active"=>1,"liveDispatch"=>2,"gestureActions"=>4,"pivotLayer"=>8,"modelToLayer"=>16,"bodies"=>32,"selectionIds"=>64,"config"=>128,_=>0};
            if let Some(sub)=self.gumball_sub {
                let DslValue::Object(members)=value else {self.terminal=Some(Invalid);return Ok((Invalid,progress));};
                let Some((field,value))=members.get_mut(self.gumball_sub_field) else {let required=match sub {GumballSub::Actions=>15,GumballSub::Model=>3,GumballSub::Config=>15};if self.gumball_sub_seen!=required {self.terminal=Some(Invalid);return Ok((Invalid,progress));}self.gumball_sub=None;self.gumball_sub_field=0;self.gumball_sub_seen=0;self.gumball_seen|=bit;self.gumball_field+=1;return Ok((Pending,progress));};
                let sub_bit=match (sub,field.as_str()){(GumballSub::Actions,"translate")=>1,(GumballSub::Actions,"rotate")=>2,(GumballSub::Actions,"scale")=>4,(GumballSub::Actions,"abort")=>8,(GumballSub::Model,"scale")=>1,(GumballSub::Model,"offset")=>2,(GumballSub::Config,"moveAxes")=>1,(GumballSub::Config,"rotate")=>2,(GumballSub::Config,"scaleAxes")=>4,(GumballSub::Config,"scaleUniform")=>8,_=>0};
                if sub_bit==0 {self.terminal=Some(Unsupported);return Ok((Unsupported,progress));}if self.gumball_sub_seen & sub_bit!=0 {self.terminal=Some(Invalid);return Ok((Invalid,progress));}
                let valid=match (sub,field.as_str(),value){
                    (GumballSub::Actions,"translate",DslValue::String(v))=>{meta.gesture_actions.as_mut().unwrap().translate=std::mem::take(v);true},
                    (GumballSub::Actions,"rotate",DslValue::String(v))=>{meta.gesture_actions.as_mut().unwrap().rotate=std::mem::take(v);true},
                    (GumballSub::Actions,"scale",DslValue::String(v))=>{meta.gesture_actions.as_mut().unwrap().scale=std::mem::take(v);true},
                    (GumballSub::Actions,"abort",DslValue::String(v))=>{meta.gesture_actions.as_mut().unwrap().abort=std::mem::take(v);true},
                    (GumballSub::Model,"scale",v)=>match optional_pair(v){Ok(Some(v))=>{meta.model_to_layer.as_mut().unwrap().scale=v;true},_=>false},
                    (GumballSub::Model,"offset",v)=>match optional_pair(v){Ok(Some(v))=>{meta.model_to_layer.as_mut().unwrap().offset=v;true},_=>false},
                    (GumballSub::Config,"moveAxes",DslValue::Bool(v))=>{meta.config.move_axes=*v;true},
                    (GumballSub::Config,"rotate",DslValue::Bool(v))=>{meta.config.rotate=*v;true},
                    (GumballSub::Config,"scaleAxes",DslValue::Bool(v))=>{meta.config.scale_axes=*v;true},
                    (GumballSub::Config,"scaleUniform",DslValue::Bool(v))=>{meta.config.scale_uniform=*v;true},_=>false};
                if !valid {self.terminal=Some(Invalid);return Ok((Invalid,progress));}self.gumball_sub_seen|=sub_bit;self.gumball_sub_field+=1;return Ok((Pending,progress));
            }
            if let Some(vector)=self.gumball_vector {
                let DslValue::Array(items)=value else {self.terminal=Some(Invalid);return Ok((Invalid,progress));};
                let Some(item)=items.get_mut(self.gumball_vector_index) else {self.gumball_vector=None;self.gumball_vector_index=0;self.gumball_seen|=bit;self.gumball_field+=1;return Ok((Pending,progress));};
                let valid=match (vector,item){(GumballVector::Ids,DslValue::String(v))=>{meta.selection_ids.push(std::mem::take(v));true},(GumballVector::Bodies,v)=>match rectangle(v){Ok(Some(v))=>{meta.bodies.push(v);true},_=>false},_=>false};
                if !valid {self.terminal=Some(Invalid);return Ok((Invalid,progress));}self.gumball_vector_index+=1;return Ok((Pending,progress));
            }
            if bit==0 {self.terminal=Some(Unsupported);return Ok((Unsupported,progress));}if self.gumball_seen & bit!=0 {self.terminal=Some(Invalid);return Ok((Invalid,progress));}
            match (name.as_str(),value){
                ("active",DslValue::Bool(v))=>meta.active=*v,
                ("liveDispatch",DslValue::Bool(v))=>meta.live_dispatch=*v,
                ("pivotLayer",v)=>match optional_pair(v){Ok(Some(v))=>meta.pivot_layer=v,_=>{self.terminal=Some(Invalid);return Ok((Invalid,progress));}},
                ("gestureActions",DslValue::Null)|( "modelToLayer",DslValue::Null)=>{},
                ("gestureActions",DslValue::Object(_))=>{meta.gesture_actions=Some(GumballGestureActions{translate:String::new(),rotate:String::new(),scale:String::new(),abort:String::new()});self.gumball_sub=Some(GumballSub::Actions);return Ok((Pending,progress));},
                ("modelToLayer",DslValue::Object(_))=>{meta.model_to_layer=Some(ModelToLayer{scale:[0.0;2],offset:[0.0;2]});self.gumball_sub=Some(GumballSub::Model);return Ok((Pending,progress));},
                ("config",DslValue::Object(_))=>{self.gumball_sub=Some(GumballSub::Config);return Ok((Pending,progress));},
                ("selectionIds",DslValue::Array(items))=>match backing::<String>(items.len(),effect){Backing::Denied=>return Ok((Pending,Default::default())),Backing::Failed=>{self.terminal=Some(Unsupported);return Ok((Unsupported,progress));},Backing::Ready(output,capacity)=>{meta.selection_ids=output;progress.retained_capacity_bytes=capacity;self.gumball_vector=Some(GumballVector::Ids);return Ok((Pending,progress));}},
                ("bodies",DslValue::Array(items))=>match backing::<[f64;4]>(items.len(),effect){Backing::Denied=>return Ok((Pending,Default::default())),Backing::Failed=>{self.terminal=Some(Unsupported);return Ok((Unsupported,progress));},Backing::Ready(output,capacity)=>{meta.bodies=output;progress.retained_capacity_bytes=capacity;self.gumball_vector=Some(GumballVector::Bodies);return Ok((Pending,progress));}},
                _=>{self.terminal=Some(Invalid);return Ok((Invalid,progress));}
            }
            self.gumball_seen|=bit;self.gumball_field+=1;return Ok((Pending,progress));
        }
        if self.in_groups {
            let DslValue::Array(groups) = value else { self.terminal = Some(Invalid); return Ok((Invalid, progress)); };
            let Some(group) = groups.get_mut(self.group) else { self.in_groups = false; self.index += 1; self.seen |= 8; return Ok((Pending, progress)); };
            let DslValue::Object(members) = group else { self.terminal = Some(Invalid); return Ok((Invalid, progress)); };
            if !self.group_active { target.groups.push(CanvasGroup { id: String::new(), opacity: 0.0, blend_mode: String::new() }); self.group_active = true; return Ok((Pending, progress)); }
            let Some((name, value)) = members.get_mut(self.group_field) else {
                if self.group_seen != 7 { self.terminal = Some(Invalid); return Ok((Invalid, progress)); }
                self.group += 1; self.group_field = 0; self.group_seen = 0; self.group_active = false; return Ok((Pending, progress));
            };
            let bit = match name.as_str() { "id" => 1, "opacity" => 2, "blendMode" => 4, _ => 0 };
            if bit == 0 { self.terminal = Some(Unsupported); return Ok((Unsupported, progress)); }
            if self.group_seen & bit != 0 { self.terminal = Some(Invalid); return Ok((Invalid, progress)); }
            let output = target.groups.last_mut().expect("funded group slot");
            let accepted = match (name.as_str(), value) {
                ("id", DslValue::String(value)) => { output.id = std::mem::take(value); true },
                ("blendMode", DslValue::String(value)) => { output.blend_mode = std::mem::take(value); true },
                ("opacity", DslValue::Number(value)) => { output.opacity = value.as_f64() as f32; true },
                _ => false,
            };
            if !accepted { self.terminal = Some(Invalid); return Ok((Invalid, progress)); }
            self.group_seen |= bit; self.group_field += 1; return Ok((Pending, progress));
        }
        if self.in_segments {
            let segment_source=if self.clips { let DslValue::Array(clips)=value else {self.terminal=Some(Invalid);return Ok((Invalid,progress));};let Some(DslValue::Object(fields))=clips.get_mut(self.clip_index) else {self.terminal=Some(Invalid);return Ok((Invalid,progress));};let Some((_,value))=fields.get_mut(self.clip_field) else {self.terminal=Some(Invalid);return Ok((Invalid,progress));};value } else {value};
            let DslValue::Array(segments) = segment_source else { self.terminal = Some(Invalid); return Ok((Invalid, progress)); };
            let Some(segment) = segments.get_mut(self.segment) else { self.in_segments = false;self.segment=0; if self.clips {self.clip_seen|=1;self.clip_field+=1;} else {self.index += 1; self.seen |= 16;} return Ok((Pending, progress)); };
            let DslValue::Object(members) = segment else { self.terminal = Some(Invalid); return Ok((Invalid, progress)); };
            let output = if self.clips {&mut target.clip_paths.as_mut().expect("funded clip backing")[self.clip_index].segments} else {target.segments.as_mut().expect("funded segment backing")};
            if !self.segment_active { output.push(Default::default()); self.segment_active = true; return Ok((Pending, progress)); }
            let Some((name, value)) = members.get_mut(self.segment_field) else { self.segment += 1; self.segment_field = 0; self.segment_seen = 0; self.segment_active = false; return Ok((Pending, progress)); };
            let bit = match name.as_str() { "kind" => 1, "to" => 2, "ctrl" => 4, "ctrl1" => 8, "ctrl2" => 16, "rx" => 32, "ry" => 64, "rotation" => 128, "largeArc" => 256, "sweep" => 512, _ => 0 };
            if bit == 0 { self.terminal = Some(Unsupported); return Ok((Unsupported, progress)); }
            if self.segment_seen & bit != 0 { self.terminal = Some(Invalid); return Ok((Invalid, progress)); }
            let output = output.last_mut().expect("funded segment slot");
            let accepted = match (name.as_str(), value) {
                ("kind", DslValue::String(value)) => { output.kind = std::mem::take(value); true },
                ("to", value) => optional_pair(value).map(|value| output.to = value).is_ok(),
                ("ctrl", value) => optional_pair(value).map(|value| output.ctrl = value).is_ok(),
                ("ctrl1", value) => optional_pair(value).map(|value| output.ctrl1 = value).is_ok(),
                ("ctrl2", value) => optional_pair(value).map(|value| output.ctrl2 = value).is_ok(),
                ("rx", value) => optional_number(value).map(|value| output.rx = value).is_ok(),
                ("ry", value) => optional_number(value).map(|value| output.ry = value).is_ok(),
                ("rotation", value) => optional_number(value).map(|value| output.rotation = value).is_ok(),
                ("largeArc", value) => optional_bool(value).map(|value| output.large_arc = value).is_ok(),
                ("sweep", value) => optional_bool(value).map(|value| output.sweep = value).is_ok(),
                _ => false,
            };
            if !accepted { self.terminal = Some(Invalid); return Ok((Invalid, progress)); }
            self.segment_seen |= bit; self.segment_field += 1; return Ok((Pending, progress));
        }
        if self.clips {
            let DslValue::Array(clips)=value else {self.terminal=Some(Invalid);return Ok((Invalid,progress));};
            let Some(clip)=clips.get_mut(self.clip_index) else {self.clips=false;self.clip_index=0;self.index+=1;self.seen|=1073741824;return Ok((Pending,progress));};
            let DslValue::Object(fields)=clip else {self.terminal=Some(Invalid);return Ok((Invalid,progress));};
            let output=target.clip_paths.as_mut().expect("funded clip backing");
            if !self.clip_active {output.push(CanvasClipPathJson {segments:Vec::new(),fill_rule:None});self.clip_active=true;return Ok((Pending,progress));}
            let Some((name,value))=fields.get_mut(self.clip_field) else {if self.clip_seen & 1 == 0 {self.terminal=Some(Invalid);return Ok((Invalid,progress));}self.clip_index+=1;self.clip_field=0;self.clip_seen=0;self.clip_active=false;return Ok((Pending,progress));};
            let bit=match name.as_str(){"segments"=>1,"fillRule"=>2,_=>0};if bit==0 {self.terminal=Some(Unsupported);return Ok((Unsupported,progress));}if self.clip_seen & bit!=0 {self.terminal=Some(Invalid);return Ok((Invalid,progress));}
            match (name.as_str(),value) {
                ("segments",DslValue::Array(segments))=>match backing::<crate::canvas2d_paint::ScenePathSegment>(segments.len(),effect){Backing::Denied=>return Ok((Pending,Default::default())),Backing::Failed=>{self.terminal=Some(Unsupported);return Ok((Unsupported,progress));},Backing::Ready(segments,capacity)=>{output.last_mut().unwrap().segments=segments;progress.retained_capacity_bytes=capacity;self.in_segments=true;return Ok((Pending,progress));}},
                ("fillRule",value)=>match optional_string(value){Ok(value)=>output.last_mut().unwrap().fill_rule=value,Err(())=>{self.terminal=Some(Invalid);return Ok((Invalid,progress));}},
                _=>{self.terminal=Some(Invalid);return Ok((Invalid,progress));}
            }
            self.clip_seen|=bit;self.clip_field+=1;return Ok((Pending,progress));
        }
        if let Some(kind)=self.vector {
            let DslValue::Array(items)=value else { self.terminal=Some(Invalid);return Ok((Invalid,progress)); };
            let Some(item)=items.get(self.vector_index) else { self.vector=None;self.vector_index=0;self.index+=1;self.seen|=match kind {VectorKind::Points=>2097152,VectorKind::Seams=>4194304,VectorKind::Transform=>8388608,VectorKind::Polygons=>16777216};return Ok((Pending,progress)); };
            let accepted=match kind {
                VectorKind::Points=>match optional_pair(item){Ok(Some(value))=>{target.points.as_mut().expect("funded points").push(value);true},_=>false},
                VectorKind::Seams=>match item.as_u64().and_then(|n|u8::try_from(n).ok()){Some(value)=>{target.seams.as_mut().expect("funded seams").push(value);true},_=>false},
                VectorKind::Transform=>match item {DslValue::Number(n)=>{target.transform.as_mut().expect("funded transform").push(n.as_f64());true},_=>false},
                VectorKind::Polygons=>match polygon(item){Ok(value)=>{target.clip_polygons.as_mut().expect("funded polygons").push(value);true},_=>false},
            };
            if !accepted {self.terminal=Some(Invalid);return Ok((Invalid,progress));}self.vector_index+=1;return Ok((Pending,progress));
        }
        if let Some(kind)=self.nested {
            let DslValue::Object(members)=value else {self.terminal=Some(Invalid);return Ok((Invalid,progress));};
            let Some((name,value))=members.get_mut(self.nested_field) else {
                if matches!(kind,NestedKind::Text) && self.nested_seen & 4 == 0 {self.terminal=Some(Invalid);return Ok((Invalid,progress));}
                self.nested=None;self.nested_field=0;self.nested_seen=0;self.index+=1;self.seen|=match kind {NestedKind::Image=>67108864,NestedKind::Text=>134217728,NestedKind::Stroke=>268435456,NestedKind::Fill=>536870912};return Ok((Pending,progress));
            };
            let bit=match (kind,name.as_str()) {(NestedKind::Image,"assetId")=>1,(NestedKind::Image,"src")=>2,(NestedKind::Image,"width")=>4,(NestedKind::Image,"height")=>8,(NestedKind::Text,"content")=>1,(NestedKind::Text,"size")=>2,(NestedKind::Text,"fontFamily")=>4,(NestedKind::Stroke,"color")=>1,(NestedKind::Stroke,"width")=>2,(NestedKind::Stroke,"dash")=>4,(NestedKind::Stroke,"dashOffset")=>8,(NestedKind::Stroke,"miterLimit")=>16,(NestedKind::Stroke,"cap")=>32,(NestedKind::Stroke,"join")=>64,(NestedKind::Stroke,"screenSpace")=>128,(NestedKind::Fill,"kind")=>1,(NestedKind::Fill,"color")=>2,(NestedKind::Fill,"x1")=>4,(NestedKind::Fill,"y1")=>8,(NestedKind::Fill,"x2")=>16,(NestedKind::Fill,"y2")=>32,(NestedKind::Fill,"cx")=>64,(NestedKind::Fill,"cy")=>128,(NestedKind::Fill,"r")=>256,(NestedKind::Fill,"stops")=>512,_=>0};
            if self.stops {
                let DslValue::Array(items)=value else {self.terminal=Some(Invalid);return Ok((Invalid,progress));};
                let Some(item)=items.get_mut(self.stop_index) else {self.stops=false;self.stop_index=0;self.nested_seen|=bit;self.nested_field+=1;return Ok((Pending,progress));};
                let DslValue::Object(fields)=item else {self.terminal=Some(Invalid);return Ok((Invalid,progress));};
                let fill=target.fill.as_mut().expect("funded fill");
                if !self.stop_active {fill.stops.push(Default::default());self.stop_active=true;return Ok((Pending,progress));}
                let Some((stop_name,stop_value))=fields.get_mut(self.stop_field) else {self.stop_index+=1;self.stop_field=0;self.stop_seen=0;self.stop_active=false;return Ok((Pending,progress));};
                let stop_bit=match stop_name.as_str(){"offset"=>1,"color"=>2,_=>0};
                if let Some(NestedVector::StopColor)=self.nested_vector {
                    let DslValue::Array(values)=stop_value else {self.terminal=Some(Invalid);return Ok((Invalid,progress));};
                    let Some(item)=values.get(self.nested_vector_index) else {self.nested_vector=None;self.nested_vector_index=0;self.stop_seen|=stop_bit;self.stop_field+=1;return Ok((Pending,progress));};
                    let DslValue::Number(n)=item else {self.terminal=Some(Invalid);return Ok((Invalid,progress));};fill.stops.last_mut().unwrap().color.as_mut().unwrap().push(n.as_f64());self.nested_vector_index+=1;return Ok((Pending,progress));
                }
                if stop_bit==0 {self.terminal=Some(Unsupported);return Ok((Unsupported,progress));}if self.stop_seen & stop_bit!=0 {self.terminal=Some(Invalid);return Ok((Invalid,progress));}
                match (stop_name.as_str(),stop_value) {
                    ("offset",DslValue::Number(n))=>fill.stops.last_mut().unwrap().offset=n.as_f64(),
                    ("color",DslValue::Null)=>{},
                    ("color",DslValue::Array(values))=>match backing::<f64>(values.len(),effect){Backing::Denied=>return Ok((Pending,Default::default())),Backing::Failed=>{self.terminal=Some(Unsupported);return Ok((Unsupported,progress));},Backing::Ready(output,capacity)=>{fill.stops.last_mut().unwrap().color=Some(output);progress.retained_capacity_bytes=capacity;self.nested_vector=Some(NestedVector::StopColor);return Ok((Pending,progress));}},
                    _=>{self.terminal=Some(Invalid);return Ok((Invalid,progress));}
                }
                self.stop_seen|=stop_bit;self.stop_field+=1;return Ok((Pending,progress));
            }
            if let Some(vector)=self.nested_vector {
                let DslValue::Array(items)=value else {self.terminal=Some(Invalid);return Ok((Invalid,progress));};
                let Some(item)=items.get(self.nested_vector_index) else {self.nested_vector=None;self.nested_vector_index=0;self.nested_seen|=bit;self.nested_field+=1;return Ok((Pending,progress));};
                let DslValue::Number(number)=item else {self.terminal=Some(Invalid);return Ok((Invalid,progress));};
                match vector {NestedVector::StrokeColor=>target.stroke.as_mut().unwrap().color.as_mut().unwrap().push(number.as_f64()),NestedVector::StrokeDash=>target.stroke.as_mut().unwrap().dash.as_mut().unwrap().push(number.as_f64()),NestedVector::FillColor=>target.fill.as_mut().unwrap().color.as_mut().unwrap().push(number.as_f64()),NestedVector::StopColor=>unreachable!()}self.nested_vector_index+=1;return Ok((Pending,progress));
            }
            if bit==0 {self.terminal=Some(Unsupported);return Ok((Unsupported,progress));}if self.nested_seen & bit != 0 {self.terminal=Some(Invalid);return Ok((Invalid,progress));}
            if matches!((kind,name.as_str()),(NestedKind::Stroke,"color"|"dash")|(NestedKind::Fill,"color")) {
                match value {DslValue::Null=>{},DslValue::Array(values)=>{match backing::<f64>(values.len(),effect){Backing::Denied=>return Ok((Pending,Default::default())),Backing::Failed=>{self.terminal=Some(Unsupported);return Ok((Unsupported,progress));},Backing::Ready(output,capacity)=>{let vector=match (kind,name.as_str()){(NestedKind::Stroke,"color")=>{target.stroke.as_mut().unwrap().color=Some(output);NestedVector::StrokeColor},(NestedKind::Stroke,_)=>{target.stroke.as_mut().unwrap().dash=Some(output);NestedVector::StrokeDash},_=>{target.fill.as_mut().unwrap().color=Some(output);NestedVector::FillColor}};progress.retained_capacity_bytes=capacity;self.nested_vector=Some(vector);return Ok((Pending,progress));}}},_=>{self.terminal=Some(Invalid);return Ok((Invalid,progress));}}
                self.nested_seen|=bit;self.nested_field+=1;return Ok((Pending,progress));
            }
            if matches!((kind,name.as_str()),(NestedKind::Fill,"stops")) {
                let DslValue::Array(values)=value else {self.terminal=Some(Invalid);return Ok((Invalid,progress));};
                match backing::<CanvasGradientStopJson>(values.len(),effect){Backing::Denied=>return Ok((Pending,Default::default())),Backing::Failed=>{self.terminal=Some(Unsupported);return Ok((Unsupported,progress));},Backing::Ready(output,capacity)=>{target.fill.as_mut().unwrap().stops=output;progress.retained_capacity_bytes=capacity;self.stops=true;return Ok((Pending,progress));}}
            }
            let valid=match (kind,name.as_str(),value) {
                (NestedKind::Image,"assetId",value)=>optional_string(value).map(|v|target.image.as_mut().unwrap().asset_id=v).is_ok(),
                (NestedKind::Image,"src",value)=>optional_string(value).map(|v|target.image.as_mut().unwrap().src=v).is_ok(),
                (NestedKind::Image,"width",value)=>optional_number(value).map(|v|target.image.as_mut().unwrap().width=v).is_ok(),
                (NestedKind::Image,"height",value)=>optional_number(value).map(|v|target.image.as_mut().unwrap().height=v).is_ok(),
                (NestedKind::Text,"content",value)=>optional_string(value).map(|v|target.text.as_mut().unwrap().content=v).is_ok(),
                (NestedKind::Text,"size",value)=>optional_number(value).map(|v|target.text.as_mut().unwrap().size=v).is_ok(),
                (NestedKind::Text,"fontFamily",DslValue::String(value))=>match TextFace::from_catalog_family(value) {Some(face)=>{target.text.as_mut().unwrap().font_family=face;true},None=>false},
                (NestedKind::Stroke,"width",value)=>optional_number(value).map(|v|target.stroke.as_mut().unwrap().width=v).is_ok(),
                (NestedKind::Stroke,"dashOffset",value)=>optional_number(value).map(|v|target.stroke.as_mut().unwrap().dash_offset=v).is_ok(),
                (NestedKind::Stroke,"miterLimit",value)=>optional_number(value).map(|v|target.stroke.as_mut().unwrap().miter_limit=v).is_ok(),
                (NestedKind::Stroke,"cap",value)=>optional_string(value).map(|v|target.stroke.as_mut().unwrap().cap=v).is_ok(),
                (NestedKind::Stroke,"join",value)=>optional_string(value).map(|v|target.stroke.as_mut().unwrap().join=v).is_ok(),
                (NestedKind::Stroke,"screenSpace",DslValue::Bool(value))=>{target.stroke.as_mut().unwrap().screen_space=*value;true},
                (NestedKind::Fill,"kind",value)=>optional_string(value).map(|v|target.fill.as_mut().unwrap().kind=v).is_ok(),
                (NestedKind::Fill,"x1",DslValue::Number(n))=>{target.fill.as_mut().unwrap().x1=n.as_f64();true},
                (NestedKind::Fill,"y1",DslValue::Number(n))=>{target.fill.as_mut().unwrap().y1=n.as_f64();true},
                (NestedKind::Fill,"x2",DslValue::Number(n))=>{target.fill.as_mut().unwrap().x2=n.as_f64();true},
                (NestedKind::Fill,"y2",DslValue::Number(n))=>{target.fill.as_mut().unwrap().y2=n.as_f64();true},
                (NestedKind::Fill,"cx",DslValue::Number(n))=>{target.fill.as_mut().unwrap().cx=n.as_f64();true},
                (NestedKind::Fill,"cy",DslValue::Number(n))=>{target.fill.as_mut().unwrap().cy=n.as_f64();true},
                (NestedKind::Fill,"r",DslValue::Number(n))=>{target.fill.as_mut().unwrap().r=n.as_f64();true},
                _=>false,
            };
            if !valid {self.terminal=Some(Invalid);return Ok((Invalid,progress));}self.nested_seen|=bit;self.nested_field+=1;return Ok((Pending,progress));
        }
        let bit = match key.as_str() { "kind" => 1, "id" => 2, "visible" => 4, "groups" => 8, "segments" => 16, "name" => 32, "x" => 64, "y" => 128, "width" => 256, "height" => 512, "x0" => 1024, "y0" => 2048, "x1" => 4096, "y1" => 8192, "dataUrl" => 16384, "role" => 32768, "utility" => 65536, "opacity" => 131072, "blendMode" => 262144, "selected" => 524288, "fillRule" => 1048576, "points"=>2097152,"seams"=>4194304,"transform"=>8388608,"clipPolygons"=>16777216,"clipRect"=>33554432,"image"=>67108864,"text"=>134217728,"stroke"=>268435456,"fill"=>536870912,"clipPaths"=>1073741824,"gumball"=>2147483648, _ => 0 };
        if bit != 0 && self.seen & bit != 0 { self.terminal = Some(Invalid); return Ok((Invalid, progress)); }
        let result = if key.len() > 12 { Unsupported } else { match (key.as_str(), value) {
            ("kind", DslValue::String(value)) if target.kind.capacity() == 0 => { target.kind = std::mem::take(value); Pending },
            ("id", DslValue::String(value)) if target.id.capacity() == 0 => { target.id = std::mem::take(value); Pending },
            ("name", DslValue::String(value)) if target.name.capacity() == 0 => { target.name = std::mem::take(value); Pending },
            ("x", DslValue::Number(value)) => { target.x = value.as_f64(); Pending },
            ("y", DslValue::Number(value)) => { target.y = value.as_f64(); Pending },
            ("width", DslValue::Number(value)) => { target.width = value.as_f64(); Pending },
            ("height", DslValue::Number(value)) => { target.height = value.as_f64(); Pending },
            ("x0", value) => if let Ok(value)=optional_number(value) { target.x0=value; Pending } else { Invalid },
            ("y0", value) => if let Ok(value)=optional_number(value) { target.y0=value; Pending } else { Invalid },
            ("x1", value) => if let Ok(value)=optional_number(value) { target.x1=value; Pending } else { Invalid },
            ("y1", value) => if let Ok(value)=optional_number(value) { target.y1=value; Pending } else { Invalid },
            ("dataUrl", value) if target.data_url.is_none() => if let Ok(value)=optional_string(value) { target.data_url=value; Pending } else { Invalid },
            ("role", value) if target.role.is_none() => if let Ok(value)=optional_string(value) { target.role=value; Pending } else { Invalid },
            ("utility", value) if target.utility.is_none() => if let Ok(value)=optional_string(value) { target.utility=value; Pending } else { Invalid },
            ("blendMode", value) if target.blend_mode.is_none() => if let Ok(value)=optional_string(value) { target.blend_mode=value; Pending } else { Invalid },
            ("fillRule", value) if target.fill_rule.is_none() => if let Ok(value)=optional_string(value) { target.fill_rule=value; Pending } else { Invalid },
            ("opacity", value) => if let Ok(value)=optional_number(value) { target.opacity=value.map(|value|value as f32); Pending } else { Invalid },
            ("selected", value) => if let Ok(value)=optional_bool(value) { target.selected=value; Pending } else { Invalid },
            ("clipRect", value) => if let Ok(value)=rectangle(value) { target.clip_rect=value; Pending } else { Invalid },
            ("gumball",DslValue::Null)=>Pending,
            ("gumball",DslValue::Object(_)) if matches!(target.gumball,CanvasGumballValue::Absent)=>{target.gumball=CanvasGumballValue::Valid(GumballMeta{active:false,live_dispatch:false,gesture_actions:None,pivot_layer:[0.0;2],model_to_layer:None,bodies:Vec::new(),selection_ids:Vec::new(),config:GumballConfig{move_axes:false,rotate:false,scale_axes:false,scale_uniform:false}});self.gumball=true;return Ok((Pending,progress));},
            ("clipPaths",DslValue::Null)=>Pending,
            ("clipPaths",DslValue::Array(values)) if target.clip_paths.is_none()=>match backing::<CanvasClipPathJson>(values.len(),effect){Backing::Denied=>return Ok((Pending,Default::default())),Backing::Failed=>Unsupported,Backing::Ready(output,capacity)=>{target.clip_paths=Some(output);progress.retained_capacity_bytes=capacity;self.clips=true;return Ok((Pending,progress));}},
            ("image" | "text" | "stroke" | "fill", DslValue::Null) => Pending,
            ("image", DslValue::Object(_)) if target.image.is_none() => {target.image=Some(Default::default());self.nested=Some(NestedKind::Image);return Ok((Pending,progress));},
            ("text", DslValue::Object(_)) if target.text.is_none() => {target.text=Some(Default::default());self.nested=Some(NestedKind::Text);return Ok((Pending,progress));},
            ("stroke", DslValue::Object(_)) if target.stroke.is_none() => {target.stroke=Some(Default::default());self.nested=Some(NestedKind::Stroke);return Ok((Pending,progress));},
            ("fill", DslValue::Object(_)) if target.fill.is_none() => {target.fill=Some(Default::default());self.nested=Some(NestedKind::Fill);return Ok((Pending,progress));},
            ("points" | "seams" | "transform" | "clipPolygons", DslValue::Null) => Pending,
            ("points" | "seams" | "transform" | "clipPolygons", DslValue::Array(values)) => {
                macro_rules! reserve { ($field:expr,$kind:expr,$ty:ty) => {{ if $field.is_some(){Invalid}else{match backing::<$ty>(values.len(),effect){Backing::Denied=>return Ok((Pending,Default::default())),Backing::Failed=>Unsupported,Backing::Ready(output,capacity)=>{$field=Some(output);progress.retained_capacity_bytes=capacity;self.vector=Some($kind);return Ok((Pending,progress));}}}}}; }
                match key.as_str(){"points"=>reserve!(target.points,VectorKind::Points,[f64;2]),"seams"=>reserve!(target.seams,VectorKind::Seams,u8),"transform"=>reserve!(target.transform,VectorKind::Transform,f64),_=>reserve!(target.clip_polygons,VectorKind::Polygons,[[f64;2];4])}
            },
            ("visible", DslValue::Bool(value)) => { target.visible = Some(*value); Pending },
            ("visible", DslValue::Null) => { target.visible = None; Pending },
            ("groups", DslValue::Array(values)) if target.groups.capacity() == 0 && values.len() <= 4 => {
                if !values.is_empty() {
                    let layout = std::alloc::Layout::array::<CanvasGroup>(values.len()).expect("bounded group count");
                    if grant.maximum_capacity_bytes < layout.size() || effect.actual().is_some() { return Ok((Pending, Default::default())); }
                    let pointer = unsafe { std::alloc::alloc(layout) }.cast::<CanvasGroup>();
                    *effect.actual() = Some(if pointer.is_null() { 0 } else { layout.size() });
                    if pointer.is_null() { self.terminal = Some(Unsupported); return Ok((Unsupported, progress)); }
                    target.groups = unsafe { Vec::from_raw_parts(pointer, 0, values.len()) };
                    progress.retained_capacity_bytes = layout.size();
                }
                self.in_groups = true; return Ok((Pending, progress));
            },
            ("groups", DslValue::Array(_)) => Unsupported,
            ("segments", DslValue::Array(values)) if target.segments.is_none() => {
                let mut output = Vec::new();
                if !values.is_empty() {
                    let Ok(layout) = std::alloc::Layout::array::<crate::canvas2d_paint::ScenePathSegment>(values.len()) else { self.terminal = Some(Unsupported); return Ok((Unsupported, progress)); };
                    if grant.maximum_capacity_bytes < layout.size() || effect.actual().is_some() { return Ok((Pending, Default::default())); }
                    let pointer = unsafe { std::alloc::alloc(layout) }.cast::<crate::canvas2d_paint::ScenePathSegment>();
                    *effect.actual() = Some(if pointer.is_null() { 0 } else { layout.size() });
                    if pointer.is_null() { self.terminal = Some(Unsupported); return Ok((Unsupported, progress)); }
                    output = unsafe { Vec::from_raw_parts(pointer, 0, values.len()) };
                    progress.retained_capacity_bytes = layout.size();
                }
                target.segments = Some(output); self.in_segments = true; return Ok((Pending, progress));
            },
            ("segments", DslValue::Array(_)) => Invalid,
            ("segments", DslValue::Null) if target.segments.is_none() => Pending,
            ("kind" | "id" | "name" | "x" | "y" | "width" | "height" | "dataUrl" | "role" | "utility" | "visible" | "blendMode" | "fillRule" | "groups" | "segments" | "points" | "seams" | "transform" | "clipPolygons" | "clipPaths" | "image" | "text" | "stroke" | "fill" | "gumball", _) => Invalid,
            _ => Unsupported,
        }};
        if result == Pending { self.index += 1; self.seen |= bit; } else { self.terminal = Some(result); }
        Ok((result, progress))
    }
}
