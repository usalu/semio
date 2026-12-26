
/// 📦️ One unit fills one buffer: every width answers the oracle's digest across escapes and multi-byte characters at its
/// border, within its grant, in units that grow with the buffers and not with the bytes.
fn bulk_rows<const WIDTH:usize>(fixture:&serde_json::Value)->(usize,std::time::Duration){
 let domain=fixture["domain"].as_str().unwrap().as_bytes();let prefix:Vec<u8>=fixture["prefix"].as_array().unwrap().iter().map(|byte|byte.as_u64().unwrap()as u8).collect();
 let mut all=0;let began=std::time::Instant::now();
 for row in fixture["rows"].as_array().unwrap(){
  let text="a".repeat(row["lead"].as_u64().unwrap()as usize)+&row["unit"].as_str().unwrap().repeat(row["repeat"].as_u64().unwrap()as usize);
  let bytes=row["canonicalBytes"].as_u64().unwrap()as usize;let expected:Vec<u8>=row["digest"].as_array().unwrap().iter().map(|byte|byte.as_u64().unwrap()as u8).collect();
  for(items,copy)in[(1,1<<20),(1000,1<<20),(1,size_of::<ArtifactCanonicalJsonCursor>())]{
   let grant=RetainedCloneGrant{maximum_items:items,maximum_copy_bytes:copy,maximum_capacity_bytes:0,maximum_release_bytes:0,maximum_depth:64};
   let mut digest=ArtifactCanonicalRecordDigest::default();let mut units=0;
   let mut unit=|digest:&mut ArtifactCanonicalRecordDigest|{let turn=match row["items"].as_u64(){
     None=>{assert_eq!(serde_json::to_string(&text).unwrap().len(),bytes);digest.advance_units::<WIDTH>(ArtifactCanonicalTreeSource::view(&text),domain,&prefix,grant)}
     Some(count)=>{let list=vec![text.clone();count as usize];assert_eq!(serde_json::to_string(&list).unwrap().len(),bytes);digest.advance_units::<WIDTH>(ArtifactCanonicalTreeSource::view(&list),domain,&prefix,grant)}
    };
    assert!(turn.work<=1);let progress=turn.result.unwrap().progress();assert!(progress.copied_bytes<=copy&&progress.copied_items<=1,"{progress:?} beyond its grant");};
   while digest.digest().is_none(){unit(&mut digest);units+=1;assert!(units<200_000,"no progress: width {WIDTH} items {items} copy {copy} bytes {bytes}")}
   assert_eq!(digest.digest().unwrap().as_slice(),expected,"width {WIDTH} items {items} copy {copy} bytes {bytes}");
   if copy==1<<20{assert!(units<=2*(bytes/WIDTH+2)+3,"{units} units for {bytes} bytes at width {WIDTH}");all+=units}
  }
 }
 (all,began.elapsed())
}

#[test]
fn bulk_record_digest_matches_portable_oracle_across_buffer_borders(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("🔣️bulk.json")).unwrap();
 for(width,(units,elapsed))in[(64,bulk_rows::<64>(&fixture)),(512,bulk_rows::<512>(&fixture)),(4096,bulk_rows::<4096>(&fixture))]{println!("[digest-width] width={width} units={units} elapsed={elapsed:?}")}
}
