# PNG Export Runtime Audit

The Raster `exportPng` action is registered as a resumable HostOnly tool. Its owned job composites the snapshot, encodes PNG, emits bounded base64 pages, seals output and completes an `ArtifactDownloadOutput`. The React typed-result decoder maps the terminal download effect to the shell, whose download handler fetches the segmented output. An accepted operation alone therefore proves neither completion nor download.

`ImageExportWork` advances composite and PNG encoding with body limits of 512, then closes the composite and encoder under original effects before it starts output pages. A large canvas can require many browser/job turns. Every 64 job advances or stage change it publishes a checkpoint containing stage and completedUnits. The 90-second browser timeout without a download is not enough to distinguish slow forward progress, a stalled grant or a fault. No independent source-level defect was established.

The strict probe should capture the operation identity, terminal status, checkpoint stage and completedUnits changes, turn count, resulting download effect and segmented transfer result, then validate PNG bytes and dimensions. Detect unchanged progress separately from a slow increasing counter and record the actual owner failure if one occurs. The previous native export tests and a stale guest do not prove the current browser path.
