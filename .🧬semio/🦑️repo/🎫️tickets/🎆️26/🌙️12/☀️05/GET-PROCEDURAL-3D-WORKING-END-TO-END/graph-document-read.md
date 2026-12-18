# Graph Document Read

CLI source cut 2951cf1de32a failed because the graph document worker called a missing GraphStoreRequest::read_document. Restored that entry as a graph-charge snapshot read using the existing custody implementation; ordinary read continues to hold the journal. Updated the existing writer-held journal fixture to call the public document method directly and retain its snapshot-versus-held assertions. No independent Rust compile or fixture run was started while browser boot was active.
