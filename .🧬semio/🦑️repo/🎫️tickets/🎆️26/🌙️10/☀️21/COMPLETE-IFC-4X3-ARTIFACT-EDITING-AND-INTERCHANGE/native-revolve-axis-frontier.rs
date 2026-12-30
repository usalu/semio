use super::*;

impl GeometryPreparationCursor {
    pub(super) fn run_revolve_axis<V:GeometryValue>(&mut self,mut current:Frame,entity:GeometryEntity<'_,V>)->Result<(),&'static str>{
        if entity.name!="IFCAXIS1PLACEMENT" || entity.args.len()!=2 {return Err("preparation-revolve-axis-arity");}
        let returned=self.read_frame(self.request.limits.depth);
        match current.stage {
            0=>{
                current.a=Self::reference(entity,1,false)?;
                let point=Self::reference(entity,0,false)?;
                self.call(current,Frame::child(7,point,0),1)
            },
            1=>{
                current.vector=returned.vector;
                self.call(current,Frame::child(7,current.a,1),2)
            },
            2=>{
                let axis=normalize_direction(returned.vector).ok_or("preparation-revolve-invalid-axis")?;
                if current.vector[2]!=0. || axis[2]!=0. {return Err("preparation-revolve-axis-off-plane");}
                let mut result=Frame::new(0,0);result.vector=current.vector;result.dims=[0.,axis[0],axis[1]];self.finish(result);Ok(())
            },
            _=>Err("preparation-revolve-invalid-axis-stage"),
        }
    }
}
