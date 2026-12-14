/// 🚪 Proves a source door has an unoverridden thermal value.
#[derive(semio_framework_value::RetireOwned)]
pub struct OriginalDoorDerivedThermal {
    lease:(usize,u16,u64),revision:[u8;32],ordinal:usize,operation:u64,generation:u64,parent:usize,
    phase:u8,target:u8,index:usize,set:usize,property:usize,byte:usize,
}
impl OriginalDoorDerivedThermal {
    /// 📥 Admits one door under the original snapshot authority.
    pub fn admit(read:&IfcSnapshotRead,revision:[u8;32],ordinal:usize,cx:&mut StepContext<'_>)->Result<Option<Self>,InferenceWorkFailure>{
        if cx.is_cancelled(){return Err(InferenceError::Cancelled.into());}
        let generation=cx.generation().0;
        if !read.commit_authority_matches(generation,revision){return Err(ValueError::invariant("door thermal revision changed").into());}
        let model=read.try_get().ok_or_else(||ValueError::invariant("door thermal read retired"))?;
        if model.openings.get_index(ordinal).is_none(){return Err(ValueError::invariant("door thermal opening missing").into());}
        let lease=read.lease_identity().ok_or_else(||ValueError::invariant("door thermal lease missing"))?;
        let parent=cx.original_source_parent()?.source_identity()?;
        if !cx.charge_retained_item(std::mem::size_of::<Option<Self>>(),0,0)?{return Ok(None);}
        Ok(Some(Self{lease,revision,ordinal,operation:cx.operation().0,generation,parent,phase:0,target:0,index:0,set:0,property:0,byte:0}))
    }
    fn scope(&self,read:&IfcSnapshotRead,ordinal:usize,cx:&StepContext<'_>)->Result<(),InferenceWorkFailure>{
        if cx.is_cancelled(){return Err(InferenceError::Cancelled.into());}
        if self.ordinal!=ordinal||read.lease_identity()!=Some(self.lease)||!read.commit_authority_matches(self.generation,self.revision)||read.try_get().is_none()||cx.operation().0!=self.operation||cx.generation().0!=self.generation||cx.original_source_parent()?.source_identity()?!=self.parent{return Err(ValueError::invariant("door thermal scope changed").into());}
        Ok(())
    }
    /// ⏱ Checks one source key byte or one cursor transition.
    pub fn step(&mut self,read:&IfcSnapshotRead,ordinal:usize,cx:&mut StepContext<'_>)->Result<bool,InferenceWorkFailure>{
        use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::OpeningKind;
        self.scope(read,ordinal,cx)?;
        if self.phase==4{return Ok(true);}
        let model=read.try_get().ok_or_else(||ValueError::invariant("door thermal read retired"))?;
        let (opening_key,opening)=model.openings.get_index(ordinal).ok_or_else(||ValueError::invariant("door thermal opening missing"))?;
        let OpeningKind::Door{door_type}= &opening.kind else{return Err(ValueError::invariant("door thermal source is not a door").into());};
        if self.phase==0 {
            let (key,kind)=model.door_types.get_index(self.index).ok_or_else(||ValueError::invariant("door thermal type missing"))?;
            if !cx.charge_work_unit(){return Ok(false);}
            let a=key.as_bytes();let b=door_type.as_bytes();let same=a.len()==b.len()&&a.get(self.byte)==b.get(self.byte);
            if same&&self.byte==a.len()&&kind.u_value.is_none(){return Err(ValueError::invariant("door thermal type has no value").into());}
            if !cx.charge_retained_item(2*std::mem::size_of::<usize>()+1,0,0)?{return Ok(false);}
            if !same{self.index+=1;self.byte=0;}else if self.byte<a.len(){self.byte+=1;}else{self.phase=1;self.index=0;self.byte=0;}
            return Ok(false);
        }
        let Some((owner,sets))=model.properties.get_index(self.index) else{return self.next_holder(cx);};
        let candidate=match self.phase {
            1=>Some((owner.as_bytes(),if self.target==0{opening_key.as_bytes()}else{door_type.as_bytes()})),
            2=>sets.get_index(self.set).map(|(key,_)|(key.as_bytes(),b"Pset_DoorCommon".as_slice())),
            3=>{let (_,rows)=sets.get_index(self.set).ok_or_else(||ValueError::invariant("door thermal set missing"))?;rows.get_index(self.property).map(|(key,_)|(key.as_bytes(),b"ThermalTransmittance".as_slice()))},
            _=>return Err(ValueError::invariant("door thermal phase invalid").into()),
        };
        let Some((a,b))=candidate else{return self.next_holder(cx);};
        if !cx.charge_work_unit(){return Ok(false);}
        let same=a.len()==b.len()&&a.get(self.byte)==b.get(self.byte);
        if same&&self.byte==a.len()&&self.phase==3{return Err(ValueError::invariant("authored door thermal override exists").into());}
        if !cx.charge_retained_item(4*std::mem::size_of::<usize>()+1,0,0)?{return Ok(false);}
        if !same{match self.phase{1=>self.index+=1,2=>self.set+=1,3=>self.property+=1,_=>unreachable!()};self.byte=0;}else if self.byte<a.len(){self.byte+=1;}else{self.phase+=1;self.byte=0;}
        Ok(false)
    }
    fn next_holder(&mut self,cx:&mut StepContext<'_>)->Result<bool,InferenceWorkFailure>{
        if !cx.charge_retained_item(4*std::mem::size_of::<usize>()+2,0,0)?{return Ok(false);}
        self.index=0;self.set=0;self.property=0;self.byte=0;
        if self.target==0{self.target=1;self.phase=1;Ok(false)}else{self.phase=4;Ok(true)}
    }
    /// 👁 Lends the completed proof only in the original scope.
    pub fn view_step(&self,read:&IfcSnapshotRead,ordinal:usize,cx:&mut StepContext<'_>)->Result<Option<()>,InferenceWorkFailure>{
        self.scope(read,ordinal,cx)?;if !cx.charge_work_unit(){return Ok(None);}Ok((self.phase==4).then_some(()))
    }
}
