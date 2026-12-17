def retry_worker(text):
    text=text.replace('        if self.storage.is_some() { return Ok(CanvasSourceWorkerStep::Refused) }\n','',1)
    start=text.index('        let Some(bytes) = std::mem::size_of::<Option<BinarySourceStorage>>().checked_mul(2)')
    end=text.index('        if cx.is_cancelled()',start)
    original=text[start:end]
    reissue='''        if let Some(storage)=self.storage.as_mut() {
            let Some((result,work))=cx.with_original_source_effect(source_worker_grant(cx,grant),|_,effect|storage.reissue_original_request(request,effect))? else {
                return Ok(CanvasSourceWorkerStep::Pending);
            };
            cx.consume_fuel(work as u64);
            match result {
                Ok(Some(progress))=>cx.consume_retained(progress)?,
                Ok(None)=>return Ok(CanvasSourceWorkerStep::Pending),
                Err(_)=>return Ok(CanvasSourceWorkerStep::Refused),
            }
        } else {
'''+''.join('    '+line for line in original.splitlines(keepends=True))+'        }\n'
    text=text[:start]+reissue+text[end:]
    start=text.index('        let Some((step, work)) = cx.with_original_source_effect(grant, |_, effect| reserve_binary_source_storage')
    end=text.index('        if cx.is_cancelled()',start)
    reserve=text[start:end]
    text=text[:start]+'''        let storage=self.storage.as_ref().expect("retained source storage");
        if !storage.is_funded() {
            if storage.capacity()!=0 { return Ok(CanvasSourceWorkerStep::Refused); }
'''+''.join('    '+line for line in reserve.splitlines(keepends=True))+'        }\n'+text[end:]
    text=text.replace('let available = cx.retained_grant();','let available = source_worker_grant(cx,grant);',1)
    text=text.replace('cx.with_original_source_effect(grant, |_, effect|','cx.with_original_source_effect(source_worker_grant(cx,grant), |_, effect|',3)
    helper='''
fn source_worker_grant(cx:&StepContext<'_>,limit:RetainedCloneGrant)->RetainedCloneGrant {
    let current=cx.retained_grant();
    RetainedCloneGrant {
        maximum_items:current.maximum_items.min(limit.maximum_items),
        maximum_copy_bytes:current.maximum_copy_bytes.min(limit.maximum_copy_bytes),
        maximum_capacity_bytes:current.maximum_capacity_bytes.min(limit.maximum_capacity_bytes),
        maximum_release_bytes:current.maximum_release_bytes.min(limit.maximum_release_bytes),
        maximum_depth:current.maximum_depth.min(limit.maximum_depth),
    }
}
'''
    marker='\n}\nmod action {'
    assert text.count(marker)==1
    return text.replace(marker,helper+marker,1)
