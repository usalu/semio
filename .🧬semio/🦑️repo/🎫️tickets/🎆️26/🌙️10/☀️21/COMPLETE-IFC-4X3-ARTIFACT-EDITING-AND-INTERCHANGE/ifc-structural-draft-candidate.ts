    if(draft&&history&&placed.findings.some(f=>f.code==="geometry.unsupported-product"&&f.message==="Error: boolean-degenerate-triangle")){
      let restoredText:string|undefined;
      if(!history.canUndo)restoredText=text;
      else{
        const plan=await planIfc4x3SourceHistory(history,control);
        if(plan){const edits=await inspectIfc4x3Source(text,plan,control,validateSourceScalar),patched=edits&&await spliceIfc4x3SourceBlob(original,text,edits,control);if(patched)restoredText=await readIfcUtf8(patched.stream(),patched.size,control);}
      }
      if(restoredText!==undefined){
        const candidate=await readIfc4x3WorkerPreview(restoredText,control).catch(error=>{if(!(error instanceof IfcWorkerUnavailableError))throw error;control.signal.throwIfAborted();return undefined;});
        if(candidate&&await runIfcEditAsync(equalIfcValueSteps(snapshot,candidate.snapshot),editControl(control)))({view:placed,products}=await finishPlacedPreview(snapshot,candidate.geometry,hasTextureMaps,previewControl));
      }
    }
