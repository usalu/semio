//! 🚪 One prevalidated exterior opaque door becomes a heat-balance face and a host cutout.

use super::*;

impl PrecomputeBuilder {
    pub(super) fn step_door(&mut self, model: &Model) {
        let door=&model.doors[self.cursor];
        let Some(host)=self.output.surfaces.get(&door.surface_id) else { return self.reject() };
        if host.class!=SurfaceClass::ExteriorWall || !matches!(host.boundary,OutsideBoundary::OutdoorAir) || !host.windows.is_empty() || !host.doors.is_empty() { return self.reject(); }
        let Some(construction)=self.output.construction_indices.get(&door.construction_id).and_then(|index|model.constructions.get(*index)) else { return self.reject() };
        if construction.layer_material_ids.is_empty() { return self.reject(); }
        let mut layers=Vec::new();
        if layers.try_reserve_exact(construction.layer_material_ids.len()).is_err() { return self.reject(); }
        for id in &construction.layer_material_ids {
            let Some(material)=self.output.material_indices.get(id).and_then(|index|model.materials.get(*index)) else { return self.reject() };
            layers.push(material);
        }
        let mut own=Vec::new();
        if own.try_reserve_exact(door.vertices_m.len()).is_err() { return self.reject(); }
        own.extend(door.vertices_m.iter().map(|vertex|rotate(*vertex,model.site.north_axis_deg)));
        let polygon=place_aperture(&host.polygon,&own,door.area_m2,door.height_m,door.sill_height_m,0,1);
        let area=surface_area_m2(&polygon);
        if !area.is_finite() || area<=0.0 || (area-door.area_m2).abs()>1e-6 || area>=host.area_m2 { return self.reject(); }
        let mut conduction=Vec::new();
        if conduction.try_reserve_exact(layers.len()).is_err() { return self.reject(); }
        conduction.extend(layers.iter().map(|material|ConductionLayer { thickness_m:material.thickness_m,conductivity_w_m_k:material.conductivity_w_m_k,volumetric_heat_capacity_j_m3k:material.density_kg_m3*material.specific_heat_j_kg_k }));
        let step_s=self.output.balance_step_s();
        let nodes=NodeChain::node_count(&conduction,step_s);
        let mut chain=NodeChain::default();
        if chain.conductance_w_m2k.try_reserve_exact(nodes.saturating_sub(1)).is_err() || chain.capacitance_j_m2k.try_reserve_exact(nodes).is_err() { return self.reject(); }
        for layer in &conduction { chain.push_layer(layer,step_s); }
        if chain.nodes()<2 { return self.reject(); }
        let outside=layers[0]; let inside=layers[layers.len()-1];
        let record=SurfacePrecompute {
            zone_id:host.zone_id,class:host.class,boundary:host.boundary,
            centroid_height_m:polygon.iter().map(|vertex|vertex[2]).sum::<f64>()/polygon.len() as f64,
            polygon,normal:host.normal,gross_area_m2:area,area_m2:area,tilt_deg:host.tilt_deg,azimuth_deg:host.azimuth_deg,
            sun_exposed:host.sun_exposed,wind_exposed:host.wind_exposed,chain,
            outside_solar_absorptance:outside.solar_absorptance,outside_emissivity:outside.thermal_absorptance,
            inside_solar_absorptance:inside.solar_absorptance,inside_emissivity:inside.thermal_absorptance,
            roughness_multiplier:outside.roughness.forced_convection_multiplier(),
            sky_isotropic_ratio:1.0,sky_horizon_ratio:1.0,casters:Vec::new(),windows:Vec::new(),doors:Vec::new(),
        };
        let nodes=record.chain.nodes();
        let Some(host)=self.output.surfaces.get_mut(&door.surface_id) else { return self.reject() };
        if host.doors.try_reserve(1).is_err() { return self.reject(); }
        match self.output.surfaces.insert(door.id,record) { Ok(None)=>{},_=>return self.reject() }
        self.output.maximum_nodes=self.output.maximum_nodes.max(nodes);
        self.output.surface_order.push(door.id);
        let Some(host)=self.output.surfaces.get_mut(&door.surface_id) else { return self.reject() };
        host.area_m2-=area;
        host.doors.push(door.id);
        self.cursor+=1;
    }
}
