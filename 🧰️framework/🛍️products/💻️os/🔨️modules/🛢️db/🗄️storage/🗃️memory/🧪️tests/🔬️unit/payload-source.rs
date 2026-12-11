use super::*;

#[test]
fn source_slots_are_unique_and_reject_stale_reuse() {
 if !process_isolated_law("payload_source_tests::source_slots_are_unique_and_reject_stale_reuse") { return; }
 let backend=DbIoBackendControl::Memory { slot:0, generation:1 };
 let mut sources=MemoryPayloadSources::default();
 let a=sources.open(backend,2,7,10).unwrap();
 let b=sources.open(backend,2,7,10).unwrap();
 let ak=a.key();let bk=b.key();
 assert_ne!(ak,bk);
 assert!(sources.pinned(2,7));
 assert!(sources.close(ak).is_ok());
 assert!(sources.close(ak).is_err());
 assert!(sources.pinned(2,7));
 assert!(sources.close(bk).is_ok());
 assert!(!sources.pinned(2,7));
 let c=sources.open(backend,2,8,10).unwrap();
 assert_ne!(ak,c.key());
 assert!(sources.get(ak).is_err());
 assert!(sources.get(c.key()).is_ok());
 drop(c);sources.reclaim();assert!(!sources.pinned(2,8));
}

#[test]
fn source_fragment_range_matches_law() {
 let fixture:serde_json::Value=serde_json::from_str(include_str!("payload-source.json")).unwrap();
 for case in fixture["cases"].as_array().unwrap() {
  let result=memory_source_fragment_len(case["offset"].as_u64().unwrap(),case["length"].as_u64().unwrap(),case["page"].as_u64().unwrap());
  assert_eq!(result,case["read"].as_u64());
 }
}

#[test]
fn source_tasks_pin_and_read_the_same_payload() {
 if !process_isolated_law("payload_source_tests::source_tasks_pin_and_read_the_same_payload") { return; }
 let backend=DbIoBackendControl::Memory { slot:0, generation:2 };
 let executor=MemoryDbIoExecutor::default();
 let mut bytes=vec![b'a';DB_IO_PAGE_BYTES+2];
 bytes[DB_IO_PAGE_BYTES-2..].copy_from_slice(b"abcd");
 let mut input=DbIoPageWriter::try_reserve(2).unwrap();
 for chunk in bytes.chunks(DB_IO_PAGE_BYTES){assert_eq!(input.write_fragment(chunk).unwrap(),chunk.len());}
 let hash=ContentHash([8;32]);
 lock(&executor.payloads)[0]=Some(MemoryPayloadOwner { generation:1, hash, pages:input.finish().unwrap() });
 let mut open=DbIoTask::PayloadSourceOpen { backend, hash };
 let (_,result)=executor.execute_step(1,&mut open).unwrap();
 let Some(DbIoResult::PayloadSource(source))=result else { panic!("source missing") };
 let key=source.key();
 let mut delete=DbIoTask::PayloadDelete { backend, hash };
 assert!(matches!(executor.execute_step(2,&mut delete),Err(DbError::Unavailable(_))));
 let mut read=DbIoTask::PayloadSourceRead { backend, source:key, offset:(DB_IO_PAGE_BYTES-2) as u64, length:4, output:DbIoPageWriter::try_reserve(1).unwrap() };
 let mut result=None;
 for _ in 0..100 { let (step,value)=executor.execute_step(3,&mut read).unwrap(); if matches!(step,DbIoExecutionStep::Complete){result=value;break} }
 let Some(DbIoResult::Pages(mut output))=result else { panic!("source read missing") };
 assert_eq!(output.page(0).unwrap(),b"abcd");
 while output.close_step().unwrap().is_some() {}
 let mut close=DbIoTask::PayloadSourceClose { backend, source:key };
 executor.execute_step(4,&mut close).unwrap();
 assert!(executor.execute_step(5,&mut close).is_err());
 executor.execute_step(6,&mut delete).unwrap();
 while executor.retirement_step().unwrap() {}
 drop(source);
}
