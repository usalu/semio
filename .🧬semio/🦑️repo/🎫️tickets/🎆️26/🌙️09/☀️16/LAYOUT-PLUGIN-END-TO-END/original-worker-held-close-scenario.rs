fn main() {
    let runtime = tokio::runtime::Builder::new_current_thread().enable_time().build().unwrap();
    runtime.block_on(async {
        for (request_id, verdict) in [(7, Ok(())), (8, Err("fixture close refused"))] {
            let (entered, observed) = oneshot::channel();
            let (release, outcome) = oneshot::channel();
            let (done, settled) = oneshot::channel();
            let state = HubState { gate: Mutex::new(Some(CloseGate { entered, verdict: outcome, done })) };
            let mut work = worker::DocumentOriginalWork::start(state, Weak::new(), request_id, ArtifactFrontier, String::from("fixture"));
            assert!(matches!(work.next().await.unwrap().frame, ServerFrame::OriginalOpened { request_id:id,.. } if id==request_id));
            work.cancel();
            tokio::time::timeout(Duration::from_secs(2), observed).await.unwrap().unwrap();
            assert!(tokio::time::timeout(Duration::from_millis(10), work.next()).await.is_err(), "terminal reply before the source close settled");
            release.send(verdict).unwrap();
            let terminal = tokio::time::timeout(Duration::from_secs(2), work.next()).await.unwrap().unwrap();
            settled.await.unwrap();
            match verdict {
                Ok(()) => assert!(matches!(terminal.frame, ServerFrame::OriginalClosed { request_id:id } if id==request_id)),
                Err(_) => assert!(matches!(terminal.frame, ServerFrame::OriginalError { request_id:id,code:OriginalErrorCode::Unavailable } if id==request_id)),
            }
            println!("held source settlement precedes terminal for request {request_id}");
        }
        let (entered, observed) = oneshot::channel();
        let (release, outcome) = oneshot::channel();
        let (done, settled) = oneshot::channel();
        let state = HubState { gate: Mutex::new(Some(CloseGate { entered, verdict: outcome, done })) };
        let mut work = worker::DocumentOriginalWork::start(state, Weak::new(), 9, ArtifactFrontier, String::from("fixture"));
        assert!(matches!(work.next().await.unwrap().frame, ServerFrame::OriginalOpened { request_id:9,.. }));
        drop(work);
        tokio::time::timeout(Duration::from_secs(2), observed).await.unwrap().unwrap();
        release.send(Ok(())).unwrap();
        tokio::time::timeout(Duration::from_secs(2), settled).await.unwrap().unwrap();
        println!("detached original worker still settled the payload after disconnect");
    });
}
