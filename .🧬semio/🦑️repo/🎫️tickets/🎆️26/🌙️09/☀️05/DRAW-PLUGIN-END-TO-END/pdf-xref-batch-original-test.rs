#[test]
fn xref_original_batches_only_prepaid_existing_page_rows() {
 let mut job=PdfWriteJob::new(DocumentScenePlan::default(),PdfWriteLimits{max_output_bytes:1<<20,..limits()});
 for index in 0..128 {job.owners.objects.push(None);job.owners.offsets.push(index*17);}
 job.phase=51;job.object=1;job.destination=0;job.owners.output.pages.push(Vec::with_capacity(PAGE));
 let stock=RetainedCloneGrant{maximum_items:64,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:256};
 let lifetime=RetainedCloneGrant{maximum_items:1<<17,maximum_copy_bytes:1<<24,maximum_capacity_bytes:1<<24,maximum_release_bytes:1<<24,maximum_depth:256};
 let mut caller=OriginalJobFixtureCaller::admit(OperationId(7312),Generation(1),lifetime,||Some(0),u64::MAX,1<<24);
 caller.bare_turn(RetainedCloneGrant{maximum_items:0,..stock},|cx|{let before=job.progress();let p=job.advance_original(cx).unwrap();assert_eq!((p.work,p.bytes),(before.work,before.bytes));Ok(())}).unwrap();
 caller.bare_turn(stock,|cx|cx.with_original_work_loan(128,u64::MAX,|cx|{
  let before=cx.retained_progress();let heap=observe(||job.advance_original(cx));let p=heap.0.unwrap();let after=cx.retained_progress();
  assert_eq!(p.work,64);assert_eq!(p.bytes,64*20);assert_eq!(job.object,65);
  assert_eq!(after.copied_items-before.copied_items,64);assert_eq!(after.copied_bytes-before.copied_bytes,64*20);
  assert_eq!((heap.1.requested_bytes,heap.1.released_bytes),(0,0));Ok(())
 })).unwrap();
 job.cancel();let(retired,output)=job.into_retirement();assert!(output.is_none());close(retired);caller.retire_exact();
}
