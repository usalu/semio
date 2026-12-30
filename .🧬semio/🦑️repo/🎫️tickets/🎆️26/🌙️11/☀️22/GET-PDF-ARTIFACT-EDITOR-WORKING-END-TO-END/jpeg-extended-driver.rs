fn main() {
    let args: Vec<_> = std::env::args_os().collect();
    let data = std::fs::read(&args[1]).unwrap();
    let input = JpegDecodeInput { data, max_pixels: 4_194_304, max_bytes: 8*1024*1024, max_segments: 256, max_working_bytes: 64*1024*1024 };
    let mut job = JpegDecodeJob::new(input).unwrap();
    for turn in 0..1_000_000 {
        let before = job.progress();
        let demand = job.next_work_unit_demand();
        if demand > 4096 { eprintln!("work demand {demand} > 4096, phase {}", before.phase); std::process::exit(2) }
        let capacity = job.next_capacity_byte_demand();
        let grant = semio_framework_value::Grant { maximum_items: 32, maximum_depth: 1, maximum_copy_bytes: 8192, maximum_capacity_bytes: capacity };
        let mut fuel = 4096;
        let mut effect = RetainedAllocationEffect { allowance: &mut fuel, grant, actual: None };
        match job.advance(&mut effect) {
            Ok((progress, receipt)) => {
                assert!(receipt.copied_items <= 32 && receipt.copied_bytes <= 8192 && receipt.retained_capacity_bytes <= capacity);
                assert_eq!(effect.actual.unwrap_or(0), receipt.retained_capacity_bytes);
                if progress.done {
                    let image = job.result().unwrap();
                    std::fs::write(&args[2], &image.pixels).unwrap();
                    println!("{} {} {} {}", image.width, image.height, turn + 1, progress.work);
                    return
                }
                if receipt.copied_items == 0 { eprintln!("no progress, phase {}", before.phase); std::process::exit(3) }
            }
            Err(error) => { eprintln!("{:?}; phase {}; turn {}", error, before.phase, turn); std::process::exit(1) }
        }
    }
    panic!("too many turns");
}
