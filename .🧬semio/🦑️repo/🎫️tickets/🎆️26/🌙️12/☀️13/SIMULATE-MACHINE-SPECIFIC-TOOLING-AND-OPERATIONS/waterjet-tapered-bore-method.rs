    /// 🕳️ Publishes a certified aligned box with a tapered through opening.
    pub fn top_entry_tapered_bore_sync(&mut self,input:&GeometryHandle,entry:[f64;3],top:f64,bottom:f64)->Result<GeometryHandle,BrepError>{
        use semio_framework_3d_brep_solid_boundaries::tapered_through_bore::TaperedThroughBore;
        let invalid=||BrepError::InvalidInput("tapered bore requires an interior top entry on aligned box stock".into());
        let Some(stock @ SolidPrimitive::Box{origin,height,..})=self.native.live_translatable_box(input.as_str()) else{return Err(invalid())};
        if !entry.into_iter().all(f64::is_finite)||(entry[2]-origin.z-height).abs()>Tol::DEFAULT.value(){return Err(invalid())}
        let center=[entry[0],entry[1]];
        let body=if top==bottom {
            semio_framework_3d_brep_native_registry::build_bored_box(stock,center,top).map_err(|error|BrepError::Operation(error.to_string()))?
        }else{
            let shape=TaperedThroughBore::new(stock,center,bottom,top).ok_or_else(invalid)?;
            semio_framework_3d_brep_native_registry::build_tapered_through_bore(shape)
        };
        let issues:Vec<_>=validate_body(&body).into_iter().filter(|issue|!issue.code.starts_with("warning-")).collect();
        if !issues.is_empty(){return Err(BrepError::Operation(format!("tapered bore boundary failed validation: {issues:?}")))}
        self.native.merge_representation(body).into_iter().next().ok_or_else(||BrepError::Operation("tapered bore publication has no solid".into()))
    }
