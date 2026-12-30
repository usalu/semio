//! 🚪 Fixed-size one-layer exterior-door preparation, detached until paid publication is implemented.

use crate::envelope::{sublayer_count, ConductionLayer, MAXIMUM_SUBLAYERS};
use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress};
use std::mem::size_of;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DoorHostScalars {
    pub door_id: u32,
    pub host_id: u32,
    pub zone_id: u32,
    pub normal: [f64; 3],
    pub tilt_deg: f64,
    pub azimuth_deg: f64,
    pub sun_exposed: bool,
    pub wind_exposed: bool,
    pub north_axis_deg: f64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DoorLayerScalars {
    pub thickness_m: f64,
    pub conductivity_w_m_k: f64,
    pub density_kg_m3: f64,
    pub specific_heat_j_kg_k: f64,
    pub solar_absorptance: f64,
    pub thermal_absorptance: f64,
    pub roughness_multiplier: f64,
}

/// 🧱 The caller supplies one immutable, already geometry-validated opaque layer and four authored corners.
pub struct DoorSeed<'a> {
    pub host: &'a DoorHostScalars,
    pub layer: &'a DoorLayerScalars,
    pub vertices_m: &'a [[f64; 3]; 4],
    pub balance_step_s: f64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DoorWorkStage { #[default] Host, Layer, Vertices, Analyze, Segments, Ready }

#[derive(Clone, Debug, PartialEq)]
pub struct FundedDoorWork {
    pub stage: DoorWorkStage,
    pub host: DoorHostScalars,
    pub layer: DoorLayerScalars,
    pub polygon: [[f64; 3]; 4],
    pub area_m2: f64,
    pub centroid_height_m: f64,
    pub segments: usize,
    pub cursor: usize,
    pub conductance: [f64; MAXIMUM_SUBLAYERS],
    pub capacitance: [f64; MAXIMUM_SUBLAYERS + 1],
}

impl Default for FundedDoorWork {
    fn default() -> Self {
        Self { stage:DoorWorkStage::Host,host:DoorHostScalars::default(),layer:DoorLayerScalars::default(),polygon:[[0.0;3];4],area_m2:0.0,centroid_height_m:0.0,segments:0,cursor:0,conductance:[0.0;MAXIMUM_SUBLAYERS],capacitance:[0.0;MAXIMUM_SUBLAYERS+1] }
    }
}

impl FundedDoorWork {
    /// 📏 Quotes the next fixed copy without allocating or inspecting unbounded source rows.
    pub fn next_copy_bytes(&self) -> usize {
        if self.stage==DoorWorkStage::Ready { return 0; }
        let header=size_of::<DoorWorkStage>()+size_of::<usize>();
        header + match self.stage {
            DoorWorkStage::Host=>size_of::<DoorHostScalars>(),
            DoorWorkStage::Layer=>size_of::<DoorLayerScalars>(),
            DoorWorkStage::Vertices=>size_of::<[f64;3]>(),
            DoorWorkStage::Analyze=>size_of::<f64>()*2+size_of::<usize>(),
            DoorWorkStage::Segments=>size_of::<f64>()*3,
            DoorWorkStage::Ready=>0,
        }
    }

    /// ⏱️ One paid scalar, corner or conduction segment; the original seed must remain unchanged.
    pub fn advance(&mut self, seed: &DoorSeed<'_>, grant: RetainedCloneGrant) -> Result<(bool,RetainedCloneProgress), &'static str> {
        if self.stage==DoorWorkStage::Ready { return Ok((true,RetainedCloneProgress::default())); }
        let copy=self.next_copy_bytes();
        if grant.maximum_items<1 || grant.maximum_depth<1 || grant.maximum_copy_bytes<copy { return Ok((false,RetainedCloneProgress::default())); }
        match self.stage {
            DoorWorkStage::Host=>{
                let host=*seed.host;
                if !host.normal.iter().chain([host.tilt_deg,host.azimuth_deg,host.north_axis_deg].iter()).all(|v|v.is_finite()) { return Err("door-host-properties"); }
                self.host=host; self.stage=DoorWorkStage::Layer;
            }
            DoorWorkStage::Layer=>{
                let layer=*seed.layer;
                if !(layer.thickness_m.is_finite() && layer.thickness_m>0.0 && layer.conductivity_w_m_k.is_finite() && layer.conductivity_w_m_k>0.0 && layer.density_kg_m3.is_finite() && layer.density_kg_m3>=0.0 && layer.specific_heat_j_kg_k.is_finite() && layer.specific_heat_j_kg_k>=0.0 && layer.solar_absorptance.is_finite() && (0.0..=1.0).contains(&layer.solar_absorptance) && layer.thermal_absorptance.is_finite() && (0.0..=1.0).contains(&layer.thermal_absorptance) && layer.roughness_multiplier.is_finite() && layer.roughness_multiplier>0.0 && seed.balance_step_s.is_finite() && seed.balance_step_s>0.0) { return Err("door-layer-properties"); }
                if !(layer.density_kg_m3*layer.specific_heat_j_kg_k).is_finite() { return Err("door-layer-overflow"); }
                self.layer=layer; self.cursor=0; self.stage=DoorWorkStage::Vertices;
            }
            DoorWorkStage::Vertices=>{
                let [x,y,z]=seed.vertices_m[self.cursor];
                if ![x,y,z].into_iter().all(f64::is_finite) { return Err("door-vertex"); }
                self.polygon[self.cursor]=crate::precompute::rotate([x,y,z],self.host.north_axis_deg);
                self.cursor+=1;
                if self.cursor==4 { self.cursor=0; self.stage=DoorWorkStage::Analyze; }
            }
            DoorWorkStage::Analyze=>{
                let area=crate::geometry::surface_area_m2(&self.polygon);
                let centroid=self.polygon.iter().map(|p|p[2]).sum::<f64>()/4.0;
                if !area.is_finite() || area<=0.0 || !centroid.is_finite() { return Err("door-area"); }
                let layer=ConductionLayer { thickness_m:self.layer.thickness_m,conductivity_w_m_k:self.layer.conductivity_w_m_k,volumetric_heat_capacity_j_m3k:self.layer.density_kg_m3*self.layer.specific_heat_j_kg_k };
                let segments=sublayer_count(&layer,seed.balance_step_s);
                if segments==0 || segments>MAXIMUM_SUBLAYERS { return Err("door-segments"); }
                self.area_m2=area; self.centroid_height_m=centroid; self.segments=segments; self.cursor=0; self.stage=DoorWorkStage::Segments;
            }
            DoorWorkStage::Segments=>{
                let thickness=self.layer.thickness_m/self.segments as f64;
                let g=self.layer.conductivity_w_m_k/thickness.max(1e-12);
                let half=0.5*(self.layer.density_kg_m3*self.layer.specific_heat_j_kg_k).max(0.0)*thickness;
                if !g.is_finite() || g<=0.0 || !half.is_finite() { return Err("door-chain-overflow"); }
                self.conductance[self.cursor]=g;
                self.capacitance[self.cursor]+=half;
                self.capacitance[self.cursor+1]=half;
                self.cursor+=1;
                if self.cursor==self.segments { self.stage=DoorWorkStage::Ready; }
            }
            DoorWorkStage::Ready=>unreachable!(),
        }
        Ok((self.stage==DoorWorkStage::Ready,RetainedCloneProgress { copied_items:1,copied_bytes:copy,..Default::default() }))
    }
}
