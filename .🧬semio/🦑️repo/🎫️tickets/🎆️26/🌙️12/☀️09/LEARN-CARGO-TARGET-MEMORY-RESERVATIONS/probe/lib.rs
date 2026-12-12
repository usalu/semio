#[test]
fn reports_reservation_while_resident() {
    println!("GRANT_PLAN={}", std::env::var("SEMIO_HOST_CAPACITY_PLAN").unwrap());
    let mut memory = vec![0_u8; 64 * 1024 * 1024];
    for page in memory.chunks_mut(4096) {
        page[0] = 1;
    }
    std::thread::sleep(std::time::Duration::from_secs(8));
    std::hint::black_box(memory);
}
