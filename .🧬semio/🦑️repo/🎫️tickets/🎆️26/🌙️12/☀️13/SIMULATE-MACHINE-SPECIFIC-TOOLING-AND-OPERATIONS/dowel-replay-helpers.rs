fn certified_dowel_pair(first:&PieceRecord,second:&PieceRecord,first_id:&str,second_id:&str,measure:&ProcessMeasure,occupied:impl IntoIterator<Item=[[f64;3];2]>)->Result<crate::dowel_jig_mating::Plan,&'static str>{
 use crate::dowel_jig_mating::{self as jig,Dowel,Jig};
 let ProcessMeasure::DowelJigMating {dowel_radius,dowel_length,socket_radius,socket_depth,minimum_web,minimum_edge,bit_radius,bit_usable,stop_depth,bushing_inner,bushing_outer,bushing_length,max_bushing_clearance,datum_a,datum_b,assembly_offset,body_a_min,body_a_max,body_b_min,body_b_max,fence_a_min,fence_a_max,fence_b_min,fence_b_max,dowel_fluted,jig_aligned_a,jig_aligned_b,clamp_a,clamp_b,glue,flute_profile,assembly,..}=measure else{return Err("expected dowel jig mating")};
 let tool=Jig{socket_radius:*socket_radius,socket_depth:*socket_depth,minimum_web:*minimum_web,minimum_edge:*minimum_edge,bit_radius:*bit_radius,bit_usable:*bit_usable,stop_depth:*stop_depth,bushing_inner:*bushing_inner,bushing_outer:*bushing_outer,bushing_length:*bushing_length,max_bushing_clearance:*max_bushing_clearance,body_a:[*body_a_min,*body_a_max],body_b:[*body_b_min,*body_b_max],fence_a:[*fence_a_min,*fence_a_max],fence_b:[*fence_b_min,*fence_b_max]};
 let dowel=Dowel{radius:*dowel_radius,length:*dowel_length,fluted:*dowel_fluted};
 let timber=first.certified_stock==Some(StockMaterial::Timber)&&second.certified_stock==Some(StockMaterial::Timber);
 let witnesses=[*jig_aligned_a,*jig_aligned_b,*clamp_a,*clamp_b,*glue,*flute_profile,*assembly].into_iter().all(|v|v);
 let occupied=occupied.into_iter().collect::<Vec<_>>();
 jig::plan([first.bounds.min,first.bounds.max],[second.bounds.min,second.bounds.max],first_id,second_id,timber,witnesses,*assembly_offset,*datum_a,*datum_b,dowel,tool,&occupied)
}
fn dowel_pair_result(kernel:&mut Brep,first:&PieceRecord,second:&PieceRecord,measure:&ProcessMeasure)->Result<StepResult,BrepError>{
 let ProcessMeasure::DowelJigMating{datum_a,datum_b,assembly_offset,socket_radius,socket_depth,dowel_length,minimum_web,..}=measure else{return Err(BrepError::InvalidInput("expected dowel jig mating".into()))};
 let pair=semio_s_artifact_process_process3d_machine_planning::dowel_pair::exact_pair(kernel,&first.handle,&second.handle,*datum_a,*datum_b,*assembly_offset,*socket_radius,*socket_depth,*dowel_length,*minimum_web)?;
 let (a,b,c)=(pair.first,pair.second,pair.dowel);
 let result=(||{if !pair.sockets[0].matches(&a)||!pair.sockets[1].matches(&b){return Err(BrepError::Operation("dowel socket evidence does not match output".into()))}let mut first_out=record_of(kernel,a.clone(),first.material)?;let mut second_out=record_of(kernel,b.clone(),second.material)?;let dowel_out=record_of(kernel,c.clone(),None)?;first_out.dowel_socket=Some(pair.sockets[0].clone());second_out.dowel_socket=Some(pair.sockets[1].clone());Ok(StepResult{outputs:vec![first_out,second_out,dowel_out],component:None,failure:None})})();
 if result.is_err(){kernel.dispose_sync(&a);kernel.dispose_sync(&b);kernel.dispose_sync(&c);}result
}
