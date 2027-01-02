//! 🧪️ Lossless work quotes separate reservations from bounded initialization.
use super::*;

#[test]
fn transform_map_and_prefix_arenas_initialize_in_bounded_runs() {
    let source = &[][..];
    let mut image = RasterImage::default();
    let mut job = Lossless::new();
    job.purpose = PREDICTOR;
    job.image_width = 4097;
    job.image_height = 1;
    job.phase = SUB_ALLOCATE;
    assert_eq!(job.capacity_demand(&image), 4097 * size_of::<u32>());
    job.step(source, &mut image, 4097).unwrap();
    assert_eq!(job.predictor.len(), 0);
    while job.phase == SUB_ALLOCATE {
        let quoted = job.copy_demand(&image);
        assert!(quoted <= CHUNK * 4);
        assert_eq!(job.capacity_demand(&image), 0);
        let before = job.predictor.len();
        job.step(source, &mut image, 4097).unwrap();
        assert_eq!((job.predictor.len() - before) * size_of::<u32>(), quoted);
    }
    assert!(job.predictor.iter().all(|value| *value == 0));

    job.groups = 12;
    job.phase = ARENA_CODES;
    assert_eq!(job.capacity_demand(&image), 60 * size_of::<Code>());
    job.step(source, &mut image, 4097).unwrap();
    assert!(job.many.codes.is_empty());
    let mut turns = 0;
    while job.phase != CODE_START {
        assert!(job.copy_demand(&image) <= CHUNK * 4);
        job.step(source, &mut image, 4097).unwrap();
        turns += 1;
        assert!(turns < 256);
    }
    assert_eq!(job.many.codes.len(), 60);
    assert_eq!(job.many.lookup.len(), 60 * LOOKUP_LENGTH);
    assert!(job.many.symbols.iter().chain(job.many.lookup.iter()).all(|value| *value == 0));
}

#[test]
fn unsupported_group_counts_do_not_request_an_allocation() {
    let mut job = Lossless::new();
    let mut image = RasterImage::default();
    job.phase = ARENA_CODES;
    job.groups = MAXIMUM_GROUPS + 1;
    assert_eq!(job.capacity_demand(&image), 0);
    assert_eq!(job.step(&[][..], &mut image, 1), Err(GROUPS));
    assert_eq!(job.many.codes.capacity(), 0);
}

#[test]
fn single_prefix_arena_is_prepared_without_uncharged_writes() {
    let source = &[][..];
    let mut image = RasterImage::default();
    let mut job = Lossless::new();
    job.width = 129;
    job.height = 65;
    job.phase = SINGLE_CODES;
    let mut turns = 0;
    while job.phase != FILL {
        let before = job.single.codes.len() * size_of::<Code>()
            + (job.single.symbols.len() + job.single.lookup.len()) * size_of::<u16>();
        let quoted = job.copy_demand(&image);
        assert!(quoted <= CHUNK * 4);
        job.step(source, &mut image, 129 * 65).unwrap();
        let after = job.single.codes.len() * size_of::<Code>()
            + (job.single.symbols.len() + job.single.lookup.len()) * size_of::<u16>();
        assert!(after - before <= quoted);
        if after > before {
            assert_eq!(after - before, quoted);
        }
        turns += 1;
        assert!(turns < 32);
    }
    assert!(turns > 10);
    assert_eq!(job.single.codes.len(), 5);
    assert_eq!(job.single.symbols.len(), SINGLE_GROUP_SYMBOLS);
    assert_eq!(job.single.lookup.len(), 5 * LOOKUP_LENGTH);
    assert!(image.pixels.is_empty());
    assert_eq!((image.width, image.height), (129, 65));
}

#[test]
fn maximum_color_cache_initializes_in_bounded_runs() {
    let source = &[0x17][..];
    let mut image = RasterImage::default();
    let mut job = Lossless::new();
    job.phase = CACHE;
    job.cursor = BitCursor::new(0, source.len());
    job.cache = vec![0x99; 2048];
    job.step(source, &mut image, 1).unwrap();
    assert_eq!(job.cache_bits, 11);
    assert!(job.cache.is_empty());
    let mut turns = 0;
    while job.phase != CODE_START {
        let quoted = job.copy_demand(&image);
        assert!(quoted <= CHUNK * 4);
        let before = job.cache.len();
        job.step(source, &mut image, 1).unwrap();
        assert_eq!((job.cache.len() - before) * size_of::<u32>(), quoted);
        turns += 1;
        assert!(turns <= 8);
    }
    assert_eq!(turns, 8);
    assert!(job.cache.iter().all(|word| *word == 0));
}

#[test]
fn full_green_prefix_alphabet_quotes_construction_before_it_writes() {
    let mut job = Lossless::new();
    let mut image = RasterImage::default();
    job.cache_bits = 11;
    job.phase = CODE_BUILD;
    job.groups = 1;
    job.single.codes.resize(5, Code::default());
    job.single.symbols.resize(SINGLE_GROUP_SYMBOLS, 0);
    job.single.lookup.resize(5 * LOOKUP_LENGTH, 0);
    job.lengths[..1768].fill(11);
    job.lengths[1768..].fill(12);
    let copy = job.copy_demand(&image);
    let work = job.code_work_demand();
    assert!(copy >= MAXIMUM_ALPHABET * 2 + LOOKUP_LENGTH * 2 + size_of::<Code>());
    assert!(work >= MAXIMUM_ALPHABET as u64 * 2 + LOOKUP_LENGTH as u64);
    assert!(work < 16_384);
    job.step(&[][..], &mut image, 1).unwrap();
    assert_eq!(job.phase, CODE_START);
    assert_eq!(job.code_index, 1);
    assert!(job.copy_demand(&image) >= MAXIMUM_ALPHABET);
    assert!(job.code_work_demand() < 16_384);
}
