//! 🔺️ Bounded derived triangle preview directly from a typed BRep snapshot.
use super::{BrepCurve,BrepSurface,Frame,SemioBrepSnapshot,Unit,bounded_labels::LabelPlan,bounded_ring_census::RingPlan};
use semio_framework_mesh_engine::io::binary::stream::{GlbAttachment,GlbCursor,GlbSource};
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetirementDemand,ValueError,ValueRefusalKind};
use semio_framework_value::retained_clone::retained_clone_grant_admits;

#[path = "📐️linework/🦀️.rs"]
mod linework;
pub(super) use linework::{ExactLines, LINEWORK_LIMIT, MAX_STAGED_EDGES};
use linework::{TOPOLOGY_EXTENSION, STAGED_LINEWORK_LIMIT, LINE_BYTES, encode_line, line_at, gltf_coordinates};

/// ⛽️ Proposed fixed work ceilings; native measurement is required.
pub const PLAN_WORK:u64=4096;pub const GLB_FRAME_WORK:u64=4096;pub const GLB_CAP:usize=8192;
fn invalid()->ValueError{ValueError::literal(ValueRefusalKind::InvalidValue,"Unsupported or invalid direct BRep preview")}
fn sub(a:[f64;3],b:[f64;3])->[f64;3]{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
fn cross(a:[f64;3],b:[f64;3])->[f64;3]{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
fn dot(a:[f64;3],b:[f64;3])->f64{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
fn finite(a:[f64;3])->bool{a.iter().all(|x|x.is_finite())}

/// 📋️ Private validated triangle input; original labels and source stay owned separately.
#[derive(semio_framework_value::RetireOwned)]
pub struct TrianglePlan{labels:LabelPlan,ring:RingPlan,positions:[[[f32;3];3];4],normals:[[f32;3];4],unit:u8,frame:u8}
/// 🧵️ Holds original source-bound plans while validating one face per turn.
#[derive(semio_framework_value::RetireOwned)]
pub struct TriangleWork{labels:Option<LabelPlan>,ring:Option<RingPlan>,positions:[[[f32;3];3];4],normals:[[f32;3];4],shell_checked:usize,face:usize,six_volume:f64,unit:u8,frame:u8,cancelled:bool,taken:bool}
impl TriangleWork{
 /// 🎟️ Consumes both bound plans only after fixed shell ownership checks and admission.
 pub fn start(source:&SemioBrepSnapshot,revision:u64,unit:Unit,frame:Frame,labels:&mut Option<LabelPlan>,ring:&mut Option<RingPlan>,effect:&mut RetainedAllocationEffect<'_>)->Result<(Option<Self>,RetainedCloneProgress),ValueError>{
  if !labels.as_ref().is_some_and(|x|x.matches(source,revision))||!ring.as_ref().is_some_and(|x|x.matches(source,revision))||source.vertices.len()!=4||source.edges.len()!=6||source.faces.len()!=4||source.shells.len()!=1||source.solids.len()!=1{return Err(invalid())}
  let d=RetirementDemand{copy_bytes:std::mem::size_of::<Self>(),depth:1,..Default::default()};if !retained_clone_grant_admits(effect.grant(),d)||effect.remaining_work_units()?<PLAN_WORK{return Ok((None,Default::default()))}if !effect.performed(PLAN_WORK)?{return Ok((None,Default::default()))}
  let shell=&source.shells[0];let solid=&source.solids[0];if shell.id.is_empty()||shell.id.len()>256||solid.id.is_empty()||solid.id.len()>256||shell.faces.len()!=4||solid.shells.len()!=1||solid.shells[0].is_void||solid.shells[0].shell!=shell.id{return Err(invalid())}
  let unit=match unit{Unit::Metre=>1,Unit::Millimetre=>2};let frame=match frame{Frame::YUp=>1,Frame::ZUp=>2};
  Ok((Some(Self{labels:labels.take(),ring:ring.take(),positions:[[[0.0;3];3];4],normals:[[0.0;3];4],shell_checked:0,face:0,six_volume:0.0,unit,frame,cancelled:false,taken:false}),RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))
 }
 fn check(&self,source:&SemioBrepSnapshot,revision:u64)->Result<(),ValueError>{if !self.labels.as_ref().is_some_and(|x|x.matches(source,revision))||!self.ring.as_ref().is_some_and(|x|x.matches(source,revision)){return Err(invalid())}Ok(())}
 /// ⏱️ Validates one planar triangle, its original straight edges and converted output.
 pub fn step(&mut self,source:&SemioBrepSnapshot,revision:u64,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,ValueError>{
  self.check(source,revision)?;if self.cancelled||self.taken{return Err(invalid())}if self.face==4{return Ok(Default::default())}
  let d=RetirementDemand{copy_bytes:std::mem::size_of::<[[f32;3];3]>()+std::mem::size_of::<[f32;3]>()+16,depth:1,..Default::default()};if !retained_clone_grant_admits(effect.grant(),d)||effect.remaining_work_units()?<PLAN_WORK{return Ok(Default::default())}if !effect.performed(PLAN_WORK)?{return Ok(Default::default())}
  if self.shell_checked<4{let face=&source.faces[self.shell_checked];if source.shells[0].faces.iter().filter(|x|x.face==face.id&&x.orientation).count()!=1{return Err(invalid())}self.shell_checked+=1;return Ok(RetainedCloneProgress{copied_items:1,copied_bytes:std::mem::size_of::<usize>(),..Default::default()})}
  let face=&source.faces[self.face];let BrepSurface::Plane{origin,normal}=&face.surface else{return Err(invalid())};if !face.orientation||!face.tol.is_finite()||face.tol<=0.0{return Err(invalid())}
  let plane=[origin.x,origin.y,origin.z];let n=[normal.x,normal.y,normal.z];let nlen=dot(n,n).sqrt();if !finite(plane)||!finite(n)||!nlen.is_finite()||nlen<=0.0{return Err(invalid())}
  let ring_index=source.loops.iter().position(|x|x.id==face.outer_loop).ok_or_else(invalid)?;let ring=self.ring.as_ref().ok_or_else(invalid)?;
  let a=ring.uses().iter().flatten().find(|x|x.ring as usize==ring_index).copied().ok_or_else(invalid)?;let b=ring.uses().get(a.next as usize).and_then(|x|*x).ok_or_else(invalid)?;let c=ring.uses().get(b.next as usize).and_then(|x|*x).ok_or_else(invalid)?;
  if b.ring as usize!=ring_index||c.ring as usize!=ring_index||c.next!=a.source||a.end!=b.start||b.end!=c.start||c.end!=a.start{return Err(invalid())}
  let point=|i:u8|->Result<[f64;3],ValueError>{let p=source.vertices.get(i as usize).ok_or_else(invalid)?.point;Ok([p.x,p.y,p.z])};let points=[point(a.start)?,point(b.start)?,point(c.start)?];
  for (j,u) in [a,b,c].iter().enumerate(){let row=source.edges.get(u.edge as usize).ok_or_else(invalid)?;let BrepCurve::Line{origin,direction}=&row.curve else{return Err(invalid())};if !row.tol.is_finite()||row.tol<=0.0{return Err(invalid())}let o=[origin.x,origin.y,origin.z];let v=[direction.x,direction.y,direction.z];let dd=dot(v,v);if !finite(o)||!finite(v)||!dd.is_finite()||dd<=f64::EPSILON{return Err(invalid())}for p in [points[j],points[(j+1)%3]]{let offset=sub(p,o);let distance=dot(cross(offset,v),cross(offset,v)).sqrt()/dd.sqrt();let t=dot(offset,v)/dd;if !finite(p)||!distance.is_finite()||distance>row.tol||!t.is_finite()||t.abs()>=1e6{return Err(invalid())}}}
  let plane_bound=face.tol*nlen;if !plane_bound.is_finite()||points.iter().any(|p|{let d=dot(sub(*p,plane),n);!d.is_finite()||d.abs()>plane_bound}){return Err(invalid())}let outward=cross(sub(points[1],points[0]),sub(points[2],points[0]));let orientation=dot(outward,n);if !finite(outward)||!orientation.is_finite()||orientation<=0.0{return Err(invalid())}
  let base=point(0)?;let six=self.six_volume+dot(sub(points[0],base),cross(sub(points[1],base),sub(points[2],base)));if !six.is_finite()||(self.face==3&&six<=0.0){return Err(invalid())}
  let converted=points.map(|point|gltf_coordinates(point,self.unit,self.frame).map(|value|value as f32));if converted.iter().flatten().any(|value|!value.is_finite()){return Err(invalid())}
  let cv=|p:[f32;3]|[p[0] as f64,p[1] as f64,p[2] as f64];let out=cross(sub(cv(converted[1]),cv(converted[0])),sub(cv(converted[2]),cv(converted[0])));let len=dot(out,out).sqrt();if !len.is_finite()||len<=0.0{return Err(invalid())}let normal=[(out[0]/len)as f32,(out[1]/len)as f32,(out[2]/len)as f32];
  self.positions[self.face]=converted;self.normals[self.face]=normal;self.six_volume=six;self.face+=1;Ok(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()})
 }
 /// 🛑️ Cancels without handing off any derived geometry.
 pub fn cancel(&mut self){self.cancelled=true}
 /// ✅️ All four source faces passed and have positive oriented volume.
 pub fn ready(&self,source:&SemioBrepSnapshot,revision:u64)->bool{!self.cancelled&&!self.taken&&self.face==4&&self.six_volume>0.0&&self.check(source,revision).is_ok()}
 /// 📤️ Transfers only the private fixed-size triangle plan.
 pub fn take(&mut self,source:&SemioBrepSnapshot,revision:u64,effect:&mut RetainedAllocationEffect<'_>)->Result<(Option<TrianglePlan>,RetainedCloneProgress),ValueError>{
  if !self.ready(source,revision){return Err(invalid())}let d=RetirementDemand{copy_bytes:std::mem::size_of::<TrianglePlan>(),depth:1,..Default::default()};if !retained_clone_grant_admits(effect.grant(),d)||!effect.performed(1)?{return Ok((None,Default::default()))}self.taken=true;Ok((Some(TrianglePlan{labels:self.labels.take().ok_or_else(invalid)?,ring:self.ring.take().ok_or_else(invalid)?,positions:self.positions,normals:self.normals,unit:self.unit,frame:self.frame}),RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))
 }
 /// 🧹️ Retires the retained source-bound plans under grants.
 pub fn detach_retirement(self)->semio_framework_value::retirement::controlled::ControlledRetirement<Self>{semio_framework_value::retirement::controlled::ControlledRetirement::new(self).unwrap_or_else(|_|panic!("triangle retirement"))}
}
impl TrianglePlan{fn matches(&self,s:&SemioBrepSnapshot,r:u64)->bool{self.labels.matches(s,r)&&self.ring.matches(s,r)}}
/// 📐️ A validated mesh view bound to the exact typed source used to derive it.
pub(super) trait PreviewGeometry {
    fn matches(&self, source: &SemioBrepSnapshot, revision: u64) -> bool;
    fn drawing_lines(&self, _source: &SemioBrepSnapshot) -> Option<ExactLines> { None }
    fn admits_drawing_lines(&self, _carrier_extent: usize) -> bool { false }
    fn staged_linework(&self, _source: &SemioBrepSnapshot) -> Option<(u8, u8)> { None }
    fn vertices(&self) -> usize;
    fn indices(&self) -> usize;
    fn position(&self, index: usize) -> Option<[f32; 3]>;
    fn normal(&self, index: usize) -> Option<[f32; 3]>;
    fn index(&self, index: usize) -> Option<u32>;
}

impl PreviewGeometry for TrianglePlan {
    fn matches(&self, source: &SemioBrepSnapshot, revision: u64) -> bool { TrianglePlan::matches(self, source, revision) }
    fn drawing_lines(&self, source: &SemioBrepSnapshot) -> Option<ExactLines> {
        ExactLines::from_snapshot(source, self.unit, self.frame)
    }
    fn admits_drawing_lines(&self, carrier_extent: usize) -> bool {
        const PREVIEW_OVERHEAD: usize = 28 + 2048 + 12 * (12 + 12 + 4) + 6;
        carrier_extent <= GLB_CAP - PREVIEW_OVERHEAD - LINEWORK_LIMIT
    }
    fn vertices(&self) -> usize { 12 }
    fn indices(&self) -> usize { 12 }
    fn position(&self, index: usize) -> Option<[f32; 3]> { self.positions.get(index / 3)?.get(index % 3).copied() }
    fn normal(&self, index: usize) -> Option<[f32; 3]> { self.normals.get(index / 3).copied() }
    fn index(&self, index: usize) -> Option<u32> { (index < 12).then_some(index as u32) }
}

struct SnapshotGlbSource<'a, Plan>(&'a Plan, &'a [u8], Option<&'a [u8]>);

impl<Plan: PreviewGeometry> GlbSource for SnapshotGlbSource<'_, Plan> {
    fn attachment(&self) -> Option<GlbAttachment<'_>> { Some(GlbAttachment { name: super::SOURCE_GLB_EXTENSION, bytes: self.1 }) }
    fn additional_attachment(&self) -> Option<GlbAttachment<'_>> {
        self.2.map(|bytes| GlbAttachment { name: TOPOLOGY_EXTENSION, bytes })
    }
    fn read_work(&self) -> u64 { 64 }
    fn valid_layout(&self) -> bool { true }
    fn vertices(&self) -> usize { self.0.vertices() }
    fn indices(&self) -> usize { self.0.indices() }
    fn has_normals(&self) -> bool { true }
    fn position(&self, index: usize) -> (Option<[f32; 3]>, u64) { (self.0.position(index), 64) }
    fn normal(&self, index: usize) -> (Option<[f32; 3]>, u64) { (self.0.normal(index), 64) }
    fn index(&self, index: usize) -> (Option<u32>, u64) { (self.0.index(index), 64) }
}
#[derive(semio_framework_value::RetireOwned)]
struct LineworkStage { index: usize, unit: u8, frame: u8, reserved: bool }

/// 🧵️ Retains the validated triangle plan and funds the GLB with its exact original carrier.
#[derive(semio_framework_value::RetireOwned)]
pub struct DirectGlb<Plan: semio_framework_value::RetireOwned = TrianglePlan> {
    plan: Option<Plan>,
    cursor: GlbCursor,
    carrier_address: usize,
    carrier_extent: usize,
    drawing: Option<Vec<u8>>,
    drawing_enabled: bool,
    staged_drawing: bool,
    fallback_pending: bool,
    linework: Option<LineworkStage>,
    bytes: Option<Vec<u8>>,
    reserved: bool,
    complete: bool,
    cancelled: bool,
    taken: bool,
}

impl<Plan: PreviewGeometry + semio_framework_value::RetireOwned> DirectGlb<Plan> {
    /// 🎟️ Binds the funded cursor to its source geometries and original carrier allocation.
    pub fn start(
        source: &SemioBrepSnapshot, revision: u64, carrier: &[u8], plan: &mut Option<Plan>,
        effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<(Option<Self>, RetainedCloneProgress), ValueError> {
        let input = plan.as_ref().filter(|input| input.matches(source, revision)).ok_or_else(invalid)?;
        let copy_bytes = std::mem::size_of::<Self>() + std::mem::size_of::<Option<Plan>>();
        let mut demand = RetirementDemand { copy_bytes, depth: 1, ..Default::default() };
        let with_lines = input.admits_drawing_lines(carrier.len());
        if with_lines {
            demand.copy_bytes += LINEWORK_LIMIT;
            demand.capacity_bytes = LINEWORK_LIMIT;
        }
        if !effect.funds(demand, 1)? || effect.remaining_work_units()? < GLB_FRAME_WORK
            || !effect.performed(GLB_FRAME_WORK)?
        {
            return Ok((None, Default::default()));
        }
        let mut drawing = None;
        let mut receipt = RetainedCloneProgress { copied_items: 1, copied_bytes: copy_bytes, ..Default::default() };
        if let Some(lines) = with_lines.then(|| input.drawing_lines(source)).flatten() {
            let mut buffer = [0; LINEWORK_LIMIT];
            if let Some(encoded) = lines.encode(&mut buffer) {
                let mut owned = Vec::new();
                *effect.actual() = Some(0);
                owned.try_reserve_exact(encoded.len()).map_err(|_| ValueError::literal(ValueRefusalKind::AllocationFailed, "BRep drawing buffer reservation failed"))?;
                let actual = owned.capacity();
                *effect.actual() = Some(actual);
                receipt.retained_capacity_bytes = actual;
                if actual > demand.capacity_bytes {
                    return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit, "BRep drawing allocation exceeds grant").with_retained_progress(receipt));
                }
                owned.extend_from_slice(encoded);
                receipt.copied_bytes += encoded.len();
                drawing = Some(owned);
            }
        }
        let cursor = GlbCursor::new_compact(&SnapshotGlbSource(input, carrier, drawing.as_deref()))
            .map_err(|_| invalid().with_retained_progress(receipt))?;
        let linework = input.staged_linework(source).filter(|_| source.edges.len() > 6 && source.edges.len() <= MAX_STAGED_EDGES)
            .map(|(unit, frame)| LineworkStage { index: 0, unit, frame, reserved: false });
        let drawing_enabled = drawing.is_some();
        let owner = Self {
            plan: plan.take(), cursor, carrier_address: carrier.as_ptr() as usize, carrier_extent: carrier.len(),
            drawing, drawing_enabled, staged_drawing: false, fallback_pending: false, linework, bytes: Some(Vec::new()),
            reserved: false, complete: false, cancelled: false, taken: false,
        };
        Ok((Some(owner), receipt))
    }

    fn input<'a>(
        &'a self, source: &SemioBrepSnapshot, revision: u64, carrier: &'a [u8],
    ) -> Result<SnapshotGlbSource<'a, Plan>, ValueError> {
        let plan = self.plan.as_ref().filter(|plan| plan.matches(source, revision)).ok_or_else(invalid)?;
        if self.carrier_address != carrier.as_ptr() as usize || self.carrier_extent != carrier.len() {
            return Err(ValueError::invariant("BRep preview changed its original carrier"));
        }
        Ok(SnapshotGlbSource(plan, carrier, self.drawing_enabled.then(|| self.drawing.as_deref()).flatten()))
    }

    /// 📏️ Quotes the minimum funded progress of the next GLB turn.
    pub fn demand(&self, source: &SemioBrepSnapshot, revision: u64, carrier: &[u8]) -> Result<(RetirementDemand, u64), ValueError> {
        let input = self.input(source, revision, carrier)?;
        if self.complete || self.cancelled { return Ok((Default::default(), 0)); }
        if let Some(stage) = &self.linework {
            let cursor = if stage.reserved && stage.index + 1 == source.edges.len() { std::mem::size_of::<GlbCursor>() } else { 0 };
            let copy_bytes = Self::LINEWORK_METADATA + LINE_BYTES + 2 + cursor;
            let capacity_bytes = if stage.reserved { 0 } else { STAGED_LINEWORK_LIMIT };
            return Ok((RetirementDemand { copy_bytes, capacity_bytes, depth: 1, ..Default::default() }, GLB_FRAME_WORK));
        }
        if self.fallback_pending {
            return Ok((RetirementDemand { copy_bytes: std::mem::size_of::<GlbCursor>() + Self::APPEND_METADATA, depth: 1, ..Default::default() }, 1));
        }
        if let Some(extent) = self.cursor.total_bytes().filter(|_| !self.reserved) {
            let copy_bytes = std::mem::size_of::<Vec<u8>>() + 1;
            return Ok((RetirementDemand { copy_bytes, capacity_bytes: extent, depth: 1, ..Default::default() }, 1));
        }
        let copy_bytes = self.cursor.next_copy_demand() + Self::APPEND_METADATA + 1;
        Ok((RetirementDemand { copy_bytes, depth: 1, ..Default::default() }, self.cursor.next_work_demand(&input)))
    }

    const APPEND_METADATA: usize = std::mem::size_of::<usize>() + std::mem::size_of::<bool>();
    const LINEWORK_METADATA: usize = std::mem::size_of::<Option<LineworkStage>>() + std::mem::size_of::<Option<Vec<u8>>>() + 3 * std::mem::size_of::<bool>();

    fn advance_linework(&mut self, source: &SemioBrepSnapshot, carrier: &[u8], effect: &mut RetainedAllocationEffect<'_>, demand: RetirementDemand) -> Result<RetainedCloneProgress, ValueError> {
        let metadata = Self::LINEWORK_METADATA;
        if !effect.funds(demand, 1)? || effect.remaining_work_units()? < GLB_FRAME_WORK {
            let fallback = RetirementDemand { copy_bytes: metadata, depth: 1, ..Default::default() };
            if !effect.funds(fallback, 1)? || !effect.performed(1)? { return Ok(Default::default()); }
            self.linework = None;
            return Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: metadata, ..Default::default() });
        }
        if !effect.performed(GLB_FRAME_WORK)? { return Ok(Default::default()); }
        let stage = self.linework.as_mut().ok_or_else(invalid)?;
        if !stage.reserved {
            let mut bytes = Vec::new();
            *effect.actual() = Some(0);
            if bytes.try_reserve_exact(STAGED_LINEWORK_LIMIT).is_err() {
                self.linework = None;
                return Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: metadata, ..Default::default() });
            }
            let capacity = bytes.capacity();
            *effect.actual() = Some(capacity);
            let mut receipt = RetainedCloneProgress { copied_items: 1, copied_bytes: metadata, retained_capacity_bytes: capacity, ..Default::default() };
            if capacity > STAGED_LINEWORK_LIMIT || capacity > effect.grant().maximum_capacity_bytes {
                self.drawing = Some(bytes); self.cancelled = true;
                return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit, "BRep drawing allocation exceeds grant").with_retained_progress(receipt));
            }
            const HEADER: &[u8] = br#"{"version":1,"edges":["#;
            bytes.extend_from_slice(HEADER);
            receipt.copied_bytes += HEADER.len();
            self.drawing = Some(bytes);
            stage.reserved = true;
            return Ok(receipt);
        }
        let mut fragment = [0; LINE_BYTES];
        let encoded = line_at(source, stage.index, stage.unit, stage.frame).and_then(|line| encode_line(stage.index, line, &mut fragment));
        let Some(length) = encoded else {
            self.linework = None;
            return Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: metadata, ..Default::default() });
        };
        let last = stage.index + 1 == source.edges.len();
        let bytes = self.drawing.as_mut().ok_or_else(invalid)?;
        if bytes.len().checked_add(length + usize::from(last) * 2).is_none_or(|n| n > STAGED_LINEWORK_LIMIT || n > bytes.capacity()) {
            self.linework = None;
            return Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: metadata, ..Default::default() });
        }
        bytes.extend_from_slice(&fragment[..length]);
        stage.index += 1;
        let mut copied_bytes = metadata + length;
        if last {
            bytes.extend_from_slice(b"]}");
            copied_bytes += 2;
            let input = SnapshotGlbSource(self.plan.as_ref().ok_or_else(invalid)?, carrier, self.drawing.as_deref());
            if let Ok(cursor) = GlbCursor::new_compact(&input) {
                self.cursor = cursor;
                self.drawing_enabled = true;
                self.staged_drawing = true;
                copied_bytes += std::mem::size_of::<GlbCursor>();
            }
            self.linework = None;
        }
        Ok(RetainedCloneProgress { copied_items: 1, copied_bytes, ..Default::default() })
    }


    /// ⏱️ Encodes a funded fragment; the original carrier stays borrowed throughout.
    pub fn step(&mut self, source: &SemioBrepSnapshot, revision: u64, carrier: &[u8], effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError> {
        let (demand, minimum_work) = self.demand(source, revision, carrier)?;
        if self.cancelled || self.taken { return Err(invalid()); }
        if self.linework.is_some() { return self.advance_linework(source, carrier, effect, demand); }
        if self.complete || !effect.funds(demand, 1)? || effect.remaining_work_units()? < minimum_work {
            return Ok(Default::default());
        }
        if self.fallback_pending {
            if !effect.performed(1)? { return Ok(Default::default()); }
            let input = SnapshotGlbSource(self.plan.as_ref().ok_or_else(invalid)?, carrier, None);
            self.cursor = GlbCursor::new_compact(&input).map_err(|_| invalid())?;
            self.drawing_enabled = false;
            self.staged_drawing = false;
            self.fallback_pending = false;
            return Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() });
        }
        let grant = effect.grant();
        let fuel = effect.remaining_work_units()?.min(GLB_FRAME_WORK);
        let input = SnapshotGlbSource(self.plan.as_ref().ok_or_else(invalid)?, carrier, self.drawing_enabled.then(|| self.drawing.as_deref()).flatten());
        let Some(extent) = self.cursor.total_bytes() else {
            let quote = grant.maximum_copy_bytes - Self::APPEND_METADATA;
            let turn = match self.cursor.prepare(&input, &mut [], 1, quote, grant.maximum_depth, fuel) {
                Ok(turn) => turn,
                Err(error) => {
                    if !effect.performed(error.work)? { return Err(invalid()); }
                    self.cancelled = true;
                    return Err(invalid().with_retained_progress(RetainedCloneProgress { copied_items: 1, copied_bytes: quote, ..Default::default() }));
                }
            };
            if !effect.performed(turn.work)? { return Err(invalid()); }
            let receipt = RetainedCloneProgress { copied_items: 1, copied_bytes: turn.copied_bytes + Self::APPEND_METADATA, ..Default::default() };
            if self.cursor.total_bytes().is_some_and(|extent| extent > GLB_CAP) {
                if self.staged_drawing {
                    self.fallback_pending = true;
                    return Ok(receipt);
                }
                self.cancelled = true;
                return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit, "BRep preview exceeds its GLB byte limit").with_retained_progress(receipt));
            }
            return Ok(receipt);
        };
        let bytes = self.bytes.as_mut().ok_or_else(invalid)?;
        if !self.reserved {
            if !effect.performed(1)? { return Err(invalid()); }
            *effect.actual() = Some(0);
            bytes.try_reserve_exact(extent).map_err(|_| ValueError::literal(ValueRefusalKind::AllocationFailed, "GLB buffer reservation failed"))?;
            let actual = bytes.capacity();
            *effect.actual() = Some(actual);
            self.reserved = true;
            let receipt = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: actual, ..Default::default() };
            if actual > effect.grant().maximum_capacity_bytes {
                self.cancelled = true;
                return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit, "GLB allocation exceeds grant").with_retained_progress(receipt));
            }
            return Ok(receipt);
        }
        const FRAGMENT: usize = 256;
        let mut fragment = [0; FRAGMENT];
        let cursor_quote = self.cursor.next_copy_demand();
        let available = grant.maximum_copy_bytes - Self::APPEND_METADATA;
        let length = FRAGMENT.min(1 + (available - cursor_quote - 1) / 2);
        let cursor_grant = available - length;
        let turn = match self.cursor.advance(&input, &mut [], &mut fragment[..length], 1, cursor_grant, grant.maximum_depth, fuel) {
            Ok(turn) => turn,
            Err(error) => {
                if !effect.performed(error.work)? { return Err(invalid()); }
                self.cancelled = true;
                return Err(invalid().with_retained_progress(RetainedCloneProgress { copied_items: 1, copied_bytes: cursor_grant, ..Default::default() }));
            }
        };
        if !effect.performed(turn.work)? { return Err(invalid()); }
        if turn.written > extent.saturating_sub(bytes.len()) || bytes.capacity() < extent {
            self.cancelled = true;
            return Err(invalid().with_retained_progress(RetainedCloneProgress { copied_items: 1, copied_bytes: turn.copied_bytes + 1, ..Default::default() }));
        }
        bytes.extend_from_slice(&fragment[..turn.written]);
        self.complete = turn.complete;
        let copied_bytes = turn.copied_bytes + turn.written + Self::APPEND_METADATA;
        Ok(RetainedCloneProgress { copied_items: 1, copied_bytes, ..Default::default() })
    }

    /// 🛑️ Withholds partial bytes once cancellation starts.
    pub fn cancel(&mut self) { self.cancelled = true; }

    /// ✅️ Whether the complete attached preview is ready for an original handoff.
    pub fn ready(&self) -> bool { self.complete && !self.cancelled && !self.taken }

    /// 📤️ Transfers only the complete preview under the same geometry and carrier authority.
    pub fn take(
        &mut self, source: &SemioBrepSnapshot, revision: u64, carrier: &[u8], effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<(Option<Vec<u8>>, RetainedCloneProgress), ValueError> {
        self.input(source, revision, carrier)?;
        if !self.ready() { return Err(invalid()); }
        let copy_bytes = 2 * std::mem::size_of::<Option<Vec<u8>>>() + std::mem::size_of::<bool>();
        let demand = RetirementDemand { copy_bytes, depth: 1, ..Default::default() };
        if !effect.funds(demand, 1)? || !effect.performed(1)? { return Ok((None, Default::default())); }
        self.taken = true;
        Ok((self.bytes.take(), RetainedCloneProgress { copied_items: 1, copied_bytes: copy_bytes, ..Default::default() }))
    }

    /// ♻️ Returns partial bytes and the source-bound plan through controlled retirement.
    pub fn detach_retirement(self) -> semio_framework_value::retirement::controlled::ControlledRetirement<Self> {
        semio_framework_value::retirement::controlled::ControlledRetirement::retain(self)
    }
}
