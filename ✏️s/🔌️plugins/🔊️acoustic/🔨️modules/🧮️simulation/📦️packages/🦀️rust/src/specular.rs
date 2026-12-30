//! 🪞 Bounded higher-order specular energy analysis for one room pair.

use super::{air_attenuation, direction_gain, heading_aim, validate_scene, Directivity, Position, Room, Scene, OCTAVE_BANDS, REFERENCE_RADIUS};
use std::f64::consts::PI;

/// 📊️ Incoherent energy metrics for a bounded specular image set.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SpecularMetrics {
    pub clarity50: Option<f64>,
    pub clarity80: Option<f64>,
    pub definition50: Option<f64>,
    pub direct_to_reverberant: Option<f64>,
    pub centre_time: Option<f64>,
}

/// 🎛️ One octave's bounded specular metrics.
#[derive(Clone, Debug, PartialEq)]
pub struct SpecularBand { pub frequency: u32, pub metrics: SpecularMetrics }

/// 🪞 Analysis of one selected source/listener pair without a diffuse tail.
#[derive(Clone, Debug, PartialEq)]
pub struct SpecularAnalysis {
    pub model: &'static str,
    pub source_id: String,
    pub receiver_id: String,
    pub max_order: u32,
    pub path_count: usize,
    pub broadband: SpecularMetrics,
    pub bands: [SpecularBand;6],
}

#[derive(Clone, Copy, Default)]
struct Energy { direct:f64, early50:f64, late50:f64, early80:f64, late80:f64, reverberant:f64, moment:f64 }
impl Energy {
    fn add(&mut self, energy:f64, elapsed:f64, direct:bool) {
        if direct { self.direct += energy; } else { self.reverberant += energy; }
        if elapsed <= 0.05 { self.early50 += energy; } else { self.late50 += energy; }
        if elapsed <= 0.08 { self.early80 += energy; } else { self.late80 += energy; }
        self.moment += energy*elapsed;
    }
    fn metrics(self) -> SpecularMetrics {
        let ratio = |a:f64,b:f64| if a > 0.0 && b > 0.0 { Some(10.0*(a.log10()-b.log10())) } else { None };
        let total = self.early50+self.late50;
        SpecularMetrics {
            clarity50:ratio(self.early50,self.late50), clarity80:ratio(self.early80,self.late80),
            definition50:(total > 0.0).then(|| (self.early50/total).min(1.0)),
            direct_to_reverberant:ratio(self.direct,self.reverberant),
            centre_time:(total > 0.0).then(|| (self.moment/total).max(0.0)),
        }
    }
}

fn distance(a:[f64;3], b:[f64;3]) -> f64 {
    let delta = [a[0]-b[0],a[1]-b[1],a[2]-b[2]];
    let squared = delta[0]*delta[0]+delta[1]*delta[1]+delta[2]*delta[2];
    let scale = delta[0].abs().max(delta[1].abs()).max(delta[2].abs());
    if squared >= f64::MIN_POSITIVE { squared.sqrt() }
    else if scale > 0.0 { let x=delta[0]/scale; let y=delta[1]/scale; let z=delta[2]/scale; scale*(x*x+y*y+z*z).sqrt() }
    else { 0.0 }
}

/// ⏱️ Maximum candidate images processed in one cursor step.
pub const MAX_STEP_PATHS: usize = 4096;

/// 📊️ Bounded progress and an optional completed analysis.
#[derive(Clone, Debug)]
pub struct SpecularProgress { pub completed:usize, pub total:usize, pub result:Option<SpecularAnalysis> }

/// 📏️ Allocation-free cursor progress.
#[derive(Clone, Copy, Debug)]
pub struct SpecularAdvance { pub completed:usize, pub total:usize, pub finished:bool }

/// 📊️ Completed metrics with IDs borrowed directly from the cursor.
#[derive(Clone, Debug)]
pub struct SpecularResultRef<'a> {
    pub model:&'static str, pub source_id:&'a str, pub receiver_id:&'a str, pub max_order:u32, pub path_count:usize,
    pub broadband:SpecularMetrics, pub bands:[SpecularBand;6],
}
impl SpecularResultRef<'_> {
    fn into_owned(self) -> SpecularAnalysis {
        SpecularAnalysis { model:self.model, source_id:self.source_id.to_owned(), receiver_id:self.receiver_id.to_owned(),
            max_order:self.max_order, path_count:self.path_count, broadband:self.broadband, bands:self.bands }
    }
}

/// 📍️ Checks that both points are distinct and strictly inside the room.
pub fn validate_pair(room: &Room, source: Position, receiver: Position) -> Result<(), &'static str> {
    let dimensions = [room.width, room.depth, room.height];
    let source = [source.x, source.y, source.z];
    let receiver = [receiver.x, receiver.y, receiver.z];
    if source.iter().chain(receiver.iter()).enumerate().any(|(i, &v)| {
        !(v > 1e-9 && v < dimensions[i % 3] - 1e-9)
    }) {
        return Err("specular analysis requires an interior source and receiver");
    }
    if source == receiver {
        return Err("source and receiver must occupy different positions");
    }
    Ok(())
}

/// 🪞 Inline resumable image traversal for one validated interior pair.
pub struct SpecularCursor {
    source_id:[u8;512], source_len:usize, receiver_id:[u8;512], receiver_len:usize,
    dimensions:[f64;3], source_position:[f64;3], receiver_position:[f64;3],
    source_power:f64, source_aim:[f64;2], source_directivity:Directivity, direct_distance:f64, speed:f64, attenuation:[f64;6],
    reflections:[[[f64;2];3];6], wall_powers:[[[f64;2];3];6], cached_tile:[i32;3], energies:[Energy;6],
    order:i32, x:i32, y:i32, z:i32, completed:usize, total:usize,
}

impl SpecularCursor {
    /// 🌱️ Validates and prepares an analysis; its retained state owns no heap allocation.
    pub fn new(scene:&Scene, source_id:&str, receiver_id:&str, max_order:u32) -> Result<Self, Vec<String>> {
        if !(2..=40).contains(&max_order) { return Err(vec!["specular order must be between 2 and 40".into()]); }
        if source_id.is_empty() || source_id.chars().count()>128 || receiver_id.is_empty() || receiver_id.chars().count()>128 { return Err(vec!["specular identifiers must contain 1–128 characters".into()]); }
        let errors=validate_scene(scene); if !errors.is_empty() { return Err(errors); }
        let source=scene.sources.iter().find(|source| source.id==source_id).ok_or_else(|| vec!["source not found".to_string()])?;
        let receiver=scene.receivers.iter().find(|receiver| receiver.id==receiver_id).ok_or_else(|| vec!["receiver not found".to_string()])?;
        Self::from_pair(&scene.room, source_id, source.position, source.power, source.heading, source.directivity, receiver_id, receiver.position, max_order)
            .map_err(|message| vec![message.into()])
    }

    /// 🌱️ Prepares one borrowed source/listener pair without allocating a scene.
    pub fn from_pair(room:&Room, source_id:&str, source:Position, source_power:f64, source_heading:f64, source_directivity:Directivity, receiver_id:&str, receiver:Position, max_order:u32) -> Result<Self, &'static str> {
        if !(2..=40).contains(&max_order) { return Err("specular order must be between 2 and 40"); }
        if source_id.is_empty() || source_id.chars().count()>128 || receiver_id.is_empty() || receiver_id.chars().count()>128 { return Err("specular identifiers must contain 1–128 characters"); }
        let dimensions=[room.width,room.depth,room.height];
        if dimensions.iter().any(|v| !(0.5..=100.0).contains(v)) || !(-20.0..=50.0).contains(&room.temperature)
            || !(10.0..=100.0).contains(&room.relative_humidity)
            || room.boundaries.iter().flatten().any(|v| !v.is_finite() || !(0.0..=1.0).contains(v))
            || !(0.01..=100.0).contains(&source_power) || !(-180.0..=180.0).contains(&source_heading) { return Err("invalid specular room or source power"); }
        let source_position=[source.x,source.y,source.z];
        let receiver_position=[receiver.x,receiver.y,receiver.z];
        validate_pair(room, source, receiver)?;
        let direct_distance=distance(source_position,receiver_position);
        let speed=343.0*((room.temperature+273.15)/293.15).sqrt();
        let reflections=std::array::from_fn(|band| std::array::from_fn(|axis| std::array::from_fn(|side| 1.0-room.boundaries[2*axis+side][band])));
        let mut source_bytes=[0;512]; source_bytes[..source_id.len()].copy_from_slice(source_id.as_bytes());
        let mut receiver_bytes=[0;512]; receiver_bytes[..receiver_id.len()].copy_from_slice(receiver_id.as_bytes());
        let order=max_order as i32; let n=max_order as usize;
        let total=1+2*n*(n+1)*(2*n+1)/3+2*n;
        Ok(Self { source_id:source_bytes, source_len:source_id.len(), receiver_id:receiver_bytes, receiver_len:receiver_id.len(),
            dimensions, source_position, receiver_position, source_power, source_aim:heading_aim(source_heading), source_directivity, direct_distance, speed, attenuation:air_attenuation(room), reflections, wall_powers:[[[1.0;2];3];6], cached_tile:[i32::MIN;3],
            energies:[Energy::default();6], order, x:-order, y:0, z:0, completed:0, total })
    }

    fn accumulate(&mut self) {
        let tile=[self.x,self.y,self.z];
        let image=std::array::from_fn(|axis| tile[axis] as f64*self.dimensions[axis] + if tile[axis].rem_euclid(2)==0 { self.source_position[axis] } else { self.dimensions[axis]-self.source_position[axis] });
        let distance=distance(image,self.receiver_position);
        let elapsed=((distance-self.direct_distance)/self.speed).max(0.0);
        let direct=self.x==0 && self.y==0 && self.z==0;
        let departure=std::array::from_fn(|axis| (self.receiver_position[axis]-image[axis]) * if tile[axis].rem_euclid(2)==0 { 1.0 } else { -1.0 });
        let gain=direction_gain(self.source_directivity,self.source_aim,departure);
        let base=self.source_power*gain/(4.0*PI*distance.max(REFERENCE_RADIUS).powi(2));
        let hits=tile.map(|n| { let n_abs=n.unsigned_abs() as usize; if n>=0 { [n_abs/2,(n_abs+1)/2] } else { [(n_abs+1)/2,n_abs/2] } });
        for axis in 0..3 {
            if self.cached_tile[axis]!=tile[axis] {
                for band in 0..6 { for side in 0..2 {
                    let mut power=1.0;
                    for _ in 0..hits[axis][side] { power *= self.reflections[band][axis][side]; }
                    self.wall_powers[band][axis][side]=power;
                } }
                self.cached_tile[axis]=tile[axis];
            }
        }
        for (band,energy) in self.energies.iter_mut().enumerate() {
            let mut strength=base*(if self.attenuation[band]==0.0 { 1.0 } else { 10_f64.powf(-self.attenuation[band]*distance/10.0) });
            for axis in 0..3 { for side in 0..2 { strength *= self.wall_powers[band][axis][side]; } }
            energy.add(strength,elapsed,direct);
        }
    }

    fn advance_tile(&mut self) {
        let y_limit=self.order-self.x.abs(); let z_limit=y_limit-self.y.abs();
        if self.z<z_limit { self.z+=1; }
        else if self.y<y_limit { self.y+=1; self.z=self.y.abs()-y_limit; }
        else if self.x<self.order { self.x+=1; self.y=self.x.abs()-self.order; self.z=0; }
    }

    /// 📊️ Borrows IDs and computes inline metrics after the final candidate.
    pub fn result_ref(&self) -> Option<SpecularResultRef<'_>> {
        if self.completed!=self.total { return None; }
        let mut broadband=Energy::default();
        for band in self.energies {
            broadband.direct+=band.direct/6.0; broadband.early50+=band.early50/6.0; broadband.late50+=band.late50/6.0;
            broadband.early80+=band.early80/6.0; broadband.late80+=band.late80/6.0; broadband.reverberant+=band.reverberant/6.0; broadband.moment+=band.moment/6.0;
        }
        let source_id=std::str::from_utf8(&self.source_id[..self.source_len]).expect("validated UTF-8");
        let receiver_id=std::str::from_utf8(&self.receiver_id[..self.receiver_len]).expect("validated UTF-8");
        Some(SpecularResultRef { model:"specular", source_id, receiver_id, max_order:self.order as u32, path_count:self.total,
            broadband:broadband.metrics(), bands:std::array::from_fn(|i| SpecularBand { frequency:OCTAVE_BANDS[i], metrics:self.energies[i].metrics() }) })
    }

    /// ➡️ Advances without allocating, capped at 4096 images; zero is invalid.
    pub fn advance(&mut self, max_paths:usize) -> Result<SpecularAdvance, &'static str> {
        if max_paths==0 { return Err("path budget must be positive"); }
        let end=self.total.min(self.completed.saturating_add(max_paths.min(MAX_STEP_PATHS)));
        while self.completed<end { self.accumulate(); self.completed+=1; if self.completed<self.total { self.advance_tile(); } }
        Ok(SpecularAdvance { completed:self.completed, total:self.total, finished:self.completed==self.total })
    }

    /// 📦️ Advances and returns an owned result on completion.
    pub fn step(&mut self, max_paths:usize) -> Result<SpecularProgress, &'static str> {
        let progress=self.advance(max_paths)?;
        Ok(SpecularProgress { completed:progress.completed, total:progress.total, result:self.result_ref().map(SpecularResultRef::into_owned) })
    }
}

/// 📐️ Integrates up to order 40 for one interior pair; no diffuse field is added.
/// At order 40, exactly 88,641 image candidates are visited. Energies are summed
/// incoherently and wall-edge/corner interference and finite-order convergence are not modeled.
pub fn analyze(scene:&Scene, source_id:&str, receiver_id:&str, max_order:u32) -> Result<SpecularAnalysis, Vec<String>> {
    let mut cursor=SpecularCursor::new(scene,source_id,receiver_id,max_order)?;
    loop { if let Some(result)=cursor.step(MAX_STEP_PATHS).expect("nonzero budget").result { return Ok(result); } }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{default_scene, Position};

    fn benchmark_scene(dimensions:[f64;3], absorption:f64) -> Scene {
        let mut scene = default_scene();
        scene.room.width=dimensions[0]; scene.room.depth=dimensions[1]; scene.room.height=dimensions[2];
        scene.room.boundaries=[[absorption;6];6];
        scene.sources[0].position=Position{x:dimensions[0]*0.24,y:dimensions[1]*0.37,z:dimensions[2]*0.31};
        scene.receivers[0].position=Position{x:dimensions[0]*0.67,y:dimensions[1]*0.51,z:dimensions[2]*0.63};
        scene
    }

    #[test]
    fn pair_preflight_covers_interior_boundary_and_coincident_points() {
        let scene = default_scene();
        let source = scene.sources[0].position;
        let receiver = scene.receivers[0].position;
        assert!(validate_pair(&scene.room, source, receiver).is_ok());
        assert!(validate_pair(&scene.room, Position { x: 0.0, ..source }, receiver).is_err());
        assert!(validate_pair(&scene.room, source, Position { z: scene.room.height, ..receiver }).is_err());
        assert!(validate_pair(&scene.room, source, source).is_err());
    }

    #[test]
    fn borrowed_cursor_result_matches_owned_without_heap_ownership() {
        assert!(!std::mem::needs_drop::<SpecularCursor>());
        assert!(!std::mem::needs_drop::<SpecularResultRef<'_>>());
        let scene=benchmark_scene([10.0,8.0,3.0],0.2);
        let expected=analyze(&scene,"source-1","receiver-1",18).unwrap();
        let mut cursor=SpecularCursor::new(&scene,"source-1","receiver-1",18).unwrap();
        assert!(cursor.result_ref().is_none()); assert!(cursor.advance(0).is_err());
        loop { if cursor.advance(37).unwrap().finished { break; } }
        let actual=cursor.result_ref().unwrap();
        assert_eq!(actual.source_id,expected.source_id); assert_eq!(actual.receiver_id,expected.receiver_id);
        assert_eq!(actual.broadband,expected.broadband); assert_eq!(actual.bands,expected.bands);
        assert_eq!(actual.path_count,expected.path_count); assert_eq!(actual.max_order,expected.max_order);
    }

    #[test]
    fn bounded_cursor_matches_single_shot_and_reports_progress() {
        assert!(!std::mem::needs_drop::<SpecularCursor>());
        let mut scene=benchmark_scene([10.0,8.0,3.0],0.2);
        scene.room.boundaries[0]=[0.01,0.1,0.2,0.7,0.99,1.0];
        scene.room.boundaries[4]=[0.0,0.5,0.8,0.7,0.99,1.0];
        for (order,budgets) in [(2,vec![1,3,4096,usize::MAX]),(40,vec![37,4096,usize::MAX])] {
            let expected=analyze(&scene,"source-1","receiver-1",order).unwrap();
            for budget in budgets {
                let mut cursor=SpecularCursor::new(&scene,"source-1","receiver-1",order).unwrap();
                assert!(cursor.step(0).is_err());
                let mut previous=0;
                loop {
                    let progress=cursor.step(budget).unwrap();
                    assert!(progress.completed-previous <= budget.min(MAX_STEP_PATHS));
                    assert_eq!(progress.total,expected.path_count);
                    if let Some(result)=progress.result { assert_eq!(progress.completed,progress.total); assert_eq!(result,expected); break; }
                    assert!(progress.completed>previous); previous=progress.completed;
                }
            }
        }
        assert!(SpecularCursor::new(&scene,"missing","receiver-1",2).is_err());
    }

    #[test]
    fn borrowed_pair_matches_scene_cursor_and_fits_bounded_turn() {
        let scene=benchmark_scene([10.0,8.0,3.0],0.2);
        let source=&scene.sources[0];
        let receiver=&scene.receivers[0];
        let mut borrowed=SpecularCursor::from_pair(&scene.room,&source.id,source.position,source.power,source.heading,source.directivity,&receiver.id,receiver.position,18).unwrap();
        while !borrowed.advance(4096).unwrap().finished {}
        assert_eq!(borrowed.result_ref().unwrap().into_owned(),analyze(&scene,&source.id,&receiver.id,18).unwrap());
        assert!(std::mem::size_of::<SpecularCursor>()<2560);
        assert!(SpecularCursor::from_pair(&scene.room,&source.id,Position{x:0.0,..source.position},source.power,source.heading,source.directivity,&receiver.id,receiver.position,18).is_err());
    }

    #[test]
    fn order_40_matches_independent_pyroomacoustics_benchmarks() {
        for (size,absorption,c50,ts) in [([6.0,5.0,2.7],0.5,17.31,0.01040),([10.0,8.0,3.0],0.2,2.35,0.05434),([6.0,5.0,2.7],0.8,37.43,0.00277),([20.0,12.0,6.0],0.2,-1.33,0.09934)] {
            let scene=benchmark_scene(size,absorption);
            let result=analyze(&scene,"source-1","receiver-1",40).unwrap();
            assert_eq!(result.path_count,88641);
            assert!((result.broadband.clarity50.unwrap()-c50).abs()<0.011);
            assert!((result.broadband.centre_time.unwrap()-ts).abs()<0.00002);
            for band in result.bands { assert!((band.metrics.clarity50.unwrap()-c50).abs()<0.011); }
        }
    }

    #[test]
    fn nonuniform_second_order_agrees_with_independent_path_sums() {
        let mut scene=benchmark_scene([10.0,8.0,3.0],0.2);
        for (wall,bands) in scene.room.boundaries.iter_mut().enumerate() {
            for (band,value) in bands.iter_mut().enumerate() { *value=0.05+0.07*wall as f64+0.04*band as f64; }
        }
        let image=analyze(&scene,"source-1","receiver-1",2).unwrap();
        let reference=crate::simulate(&scene).unwrap();
        let pair=&reference.pairs[0];
        assert_eq!(pair.reflections.len()+1,image.path_count);
        for band in 0..6 {
            let mut early=0.0; let mut late=0.0; let mut reverberant=0.0; let mut moment=0.0;
            for path in std::iter::once(&pair.direct).chain(pair.reflections.iter()) {
                let elapsed=(path.distance-pair.direct.distance)/reference.speed_of_sound;
                let energy=path.bands[band];
                if elapsed<=0.05 { early+=energy; } else { late+=energy; }
                if path.order>0 { reverberant+=energy; }
                moment+=elapsed*energy;
            }
            let metrics=&image.bands[band].metrics;
            assert!((metrics.clarity50.unwrap()-10.0*(early/late).log10()).abs()<1e-10);
            assert!((metrics.direct_to_reverberant.unwrap()-10.0*(pair.direct.bands[band]/reverberant).log10()).abs()<1e-10);
            assert!((metrics.centre_time.unwrap()-moment/(early+late)).abs()<1e-12);
        }
    }

    #[test]
    fn validation_absorption_and_reciprocity_are_explicit() {
        let mut scene=benchmark_scene([10.0,8.0,3.0],0.2);
        assert!(analyze(&scene,"source-1","receiver-1",1).is_err());
        assert!(analyze(&scene,"source-1","receiver-1",41).is_err());
        assert!(analyze(&scene,"missing","receiver-1",2).is_err());
        let forward=analyze(&scene,"source-1","receiver-1",2).unwrap();
        assert_eq!(forward.path_count,25);
        std::mem::swap(&mut scene.sources[0].position,&mut scene.receivers[0].position);
        let reverse=analyze(&scene,"source-1","receiver-1",2).unwrap();
        assert!((forward.broadband.centre_time.unwrap()-reverse.broadband.centre_time.unwrap()).abs()<1e-12);
        scene.sources[0].position.x=0.0;
        assert!(analyze(&scene,"source-1","receiver-1",2).is_err());
        scene.sources[0].position.x=2.4; scene.room.boundaries=[[1.0;6];6];
        let result=analyze(&scene,"source-1","receiver-1",40).unwrap();
        assert_eq!(result.broadband.clarity50,None);
        assert_eq!(result.broadband.definition50,Some(1.0));
        assert_eq!(result.broadband.direct_to_reverberant,None);
        assert_eq!(result.broadband.centre_time,Some(0.0));
    }
}
