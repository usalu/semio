use super::*;

#[test]
fn native_owned_frame_keeps_its_allocation_on_delivery_and_refusal() {
    let law: serde_json::Value = serde_json::from_str(include_str!("owned-frame.json")).unwrap();
    let payload: Vec<u8> = law["payload"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u8).collect();
    for row in law["cases"].as_array().unwrap() {
        let (sender, receiver) = semio_framework_async::block_on(semio_framework_actor::ThreadTransport::new_pair());
        let sender = ShardTransports::SharedThread(SharedThreadTransport(Arc::new(sender)));
        if row["name"] == "closed" { semio_framework_async::block_on(sender.kill()); }
        let mut frame = Vec::with_capacity(payload.len() + 16);
        frame.extend_from_slice(&payload);
        let pointer = frame.as_ptr();
        let capacity = frame.capacity();
        let closed = row["name"] == "closed";
        let worker = (!closed).then(|| std::thread::spawn(move || semio_framework_async::block_on(receiver.recv_deadline(std::time::Duration::from_secs(2)))));
        let result = sender.try_send_owned_frame(frame);
        let received = result.is_ok();
        let owner = match result { Ok(()) => worker.unwrap().join().unwrap().unwrap(), Err(owner) => owner };
        assert_eq!(received, row["received"].as_bool().unwrap());
        assert_eq!(owner.as_ptr() == pointer && owner.capacity() == capacity, row["sameAllocation"].as_bool().unwrap());
        assert_eq!(owner, payload);
    }
}
