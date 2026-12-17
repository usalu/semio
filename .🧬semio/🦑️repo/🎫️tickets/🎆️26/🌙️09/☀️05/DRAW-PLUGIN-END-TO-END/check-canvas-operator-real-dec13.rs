#[test]
fn operator_real_limits_type_and_original_grant(){
 let mut grant=STOCK;grant.maximum_items=17;grant.maximum_copy_bytes=800;grant.maximum_capacity_bytes=1000;grant.maximum_release_bytes=900;grant.maximum_depth=7;
 let result=bounded_canvas_operator_limits(grant,500,limits().painter).unwrap();
 assert_eq!((result.source_bytes,result.layers,result.rasters,result.parse_depth,result.native_work,result.layer_batch),(800,17,17,7,500,8));
 assert_eq!((result.native_demand.copy_bytes,result.native_demand.capacity_bytes,result.native_demand.release_bytes,result.native_demand.depth),(800,0,900,7));
 assert_eq!((result.painter.group_depth,result.painter.item_limit,result.painter.byte_limit),(4,17,800));
}
