use semio_framework_image_decoding::{ImageDecodeInput, ImageDecodeJob, ImageDecodeError};
use semio_framework_value::{RetainedAllocationEffect, retained_clone::RetainedCloneGrant};

fn run(source: &str, output: &std::path::Path, maximum_items: usize) {
    let contract = ImageDecodeInput { mime: "image/jpeg", data: source, max_source_bytes: 409_600, max_bytes: 307_200, max_pixels: 4_194_304, max_chunks: 256 };
    let mut image = ImageDecodeJob::new(contract).unwrap();
    let mut cancelled = ImageDecodeJob::new(contract).unwrap();
    let copy = source.to_owned();
    let initial = image.progress();
    let mut remaining = 4096;
    let mut actual = None;
    let grant = RetainedCloneGrant { maximum_items, maximum_copy_bytes: 4096 * 256, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 1 };
    let mut effect = RetainedAllocationEffect { remaining: &mut remaining, actual_bytes: &mut actual, grant, start: 4096 };
    assert!(matches!(image.advance(&copy, &mut effect), Err(ImageDecodeError::Invalid("Original encoded image source changed"))));
    assert_eq!(effect.performed_work(), 0);
    assert_eq!(image.progress(), initial);
    assert!(cancelled.advance(source, &mut effect).unwrap().1.copied_items > 0);
    cancelled.cancel();
    assert!(matches!(cancelled.advance(source, &mut effect), Err(ImageDecodeError::Cancelled)));
    assert!(matches!(cancelled.result(), Err(ImageDecodeError::Cancelled)));

    let mut advanced = 0;
    let mut allocations = 0;
    let mut largest_allocation = 0;
    while !image.progress().done {
        let start = image.progress();
        let work = image.next_work_unit_demand().unwrap();
        let capacity = image.next_capacity_byte_demand().unwrap();
        assert!(work <= 4096);
        if capacity > 0 {
            let mut short_fuel = 4096;
            let mut amount = None;
            let mut short = RetainedAllocationEffect {
                remaining: &mut short_fuel,
                actual_bytes: &mut amount,
                grant: RetainedCloneGrant { maximum_capacity_bytes: capacity - 1, ..grant },
                start: 4096,
            };
            assert_eq!(image.advance(source, &mut short).unwrap(), (start, Default::default()));
            assert_eq!(short.performed_work(), 0);
        }
        let mut fuel = 4096;
        let mut amount = None;
        let mut effect = RetainedAllocationEffect {
            remaining: &mut fuel,
            actual_bytes: &mut amount,
            grant: RetainedCloneGrant { maximum_capacity_bytes: capacity, ..grant },
            start: 4096,
        };
        let (checkpoint, receipt) = image.advance(source, &mut effect).unwrap();
        assert!(receipt.copied_items > 0 && receipt.fits(effect.grant()), "stalled in {}", start.phase);
        assert!(checkpoint.work - start.work <= 4096);
        assert_eq!(u128::from(checkpoint.work - start.work), effect.performed_work());
        assert_eq!(amount.unwrap_or(0), receipt.retained_capacity_bytes);
        if capacity > 0 {
            assert_eq!(receipt.retained_capacity_bytes, capacity);
            allocations += 1;
            largest_allocation = largest_allocation.max(capacity);
        }
        if !checkpoint.done { assert!(matches!(image.result(), Err(ImageDecodeError::Incomplete))); }
        advanced += 1;
        assert!(advanced < 1_000_000);
    }
    let raster = image.result().unwrap();
    assert_eq!((raster.width, raster.height), (1450, 1450));
    std::fs::write(output, &raster.pixels).unwrap();
    assert!(image.take_result(RetainedCloneGrant { maximum_copy_bytes: 0, ..grant }).unwrap().is_none());
    assert!(image.take_result(grant).unwrap().is_some());
    assert!(matches!(image.take_result(grant), Err(ImageDecodeError::Incomplete)));
    assert_eq!(allocations, 8);
    println!("{maximum_items} items granted, {advanced} source/decoder turns, {allocations} exact allocations, largest {largest_allocation} bytes");
    if maximum_items == 4096 { assert!(advanced < 10_000); }
}
fn main() {
    let mut args = std::env::args_os().skip(1);
    let source = std::fs::read_to_string(args.next().unwrap()).unwrap();
    let target = args.next().unwrap();
    let items = args.next().unwrap().to_string_lossy().parse().unwrap();
    run(&source, std::path::Path::new(&target), items);
}
