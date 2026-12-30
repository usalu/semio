//! ☀️ Funded unshaded host/door solar reduction for the deliberately narrow first slice.

use crate::solar::{incidence_cosine,SkyState};
use semio_framework_value::{RetainedCloneGrant,RetainedCloneProgress};
use std::mem::size_of;

#[derive(Clone,Copy,Debug)]
pub struct OpaqueOpticalFace {
    pub id: u32,
    pub normal: [f64;3],
    pub area_m2: f64,
    pub outside_solar_absorptance: f64,
    pub sun_exposed: bool,
}

#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct OpaqueOpticalRow { pub id:u32,pub incident_w_m2:f64,pub absorbed_w:f64 }

#[derive(Clone,Debug,Default,PartialEq)]
pub struct OpaqueOpticalWork { pub cursor:usize,pub rows:[OpaqueOpticalRow;2] }

impl OpaqueOpticalWork {
    /// 🌤️ One face per paid turn; caller proves no windows or shadow casters are present and supplies net host area.
    pub fn advance(&mut self, faces:&[OpaqueOpticalFace;2], sky:&SkyState, grant:RetainedCloneGrant) -> Result<(bool,RetainedCloneProgress), &'static str> {
        if self.cursor==2 { return Ok((true,RetainedCloneProgress::default())); }
        if self.cursor>2 { return Err("door-optical-cursor"); }
        let copy=size_of::<OpaqueOpticalRow>()+size_of::<usize>();
        if grant.maximum_items<1 || grant.maximum_depth<1 || grant.maximum_copy_bytes<copy { return Ok((false,RetainedCloneProgress::default())); }
        let face=faces[self.cursor];
        if !face.area_m2.is_finite() || face.area_m2<=0.0 || !face.outside_solar_absorptance.is_finite() || !(0.0..=1.0).contains(&face.outside_solar_absorptance) || !face.normal.into_iter().all(f64::is_finite) { return Err("door-optical-face"); }
        let incident=if face.sun_exposed && sky.sun[2]>0.0 {
            let lit=if incidence_cosine(face.normal,sky.sun)<=0.0 {0.0} else {1.0};
            sky.incident(face.normal,lit,1.0,1.0).total_w_m2()
        } else {0.0};
        let absorbed=incident*face.area_m2*face.outside_solar_absorptance;
        if !incident.is_finite() || !absorbed.is_finite() { return Err("door-optical-overflow"); }
        self.rows[self.cursor]=OpaqueOpticalRow { id:face.id,incident_w_m2:incident,absorbed_w:absorbed };
        self.cursor+=1;
        Ok((self.cursor==2,RetainedCloneProgress { copied_items:1,copied_bytes:copy,..Default::default() }))
    }
}
