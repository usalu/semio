#[derive(Debug)]
struct Pages { frame_generation: u64 }
#[derive(Debug)]
struct PreparedRasterProducer {
    key: &'static str,
    pages: Option<Pages>,
    frame_generation: Option<u64>,
    closing: bool,
}

impl PreparedRasterProducer {
    fn new(key: &'static str, initial: Option<u64>, pages: Option<u64>, closing: bool) -> Self {
        Self { key, pages: pages.map(|frame_generation| Pages { frame_generation }), frame_generation: initial, closing }
    }
}

struct Limits { max_upload_items: usize }
struct PreparedRenderInput {
    uploads: Vec<()>,
    raster_producers: Vec<PreparedRasterProducer>,
    limits: Limits,
    preview_generation: u64,
    can_allocate: bool,
}

impl PreparedRenderInput {
    fn try_push_raster_producer(&mut self, producer: PreparedRasterProducer) -> Result<(), PreparedRasterProducer> {
        if !self.can_allocate {
            return Err(producer);
        }
        self.raster_producers.push(producer);
        Ok(())
    }
}

#[test]
fn scene_producer_is_bound_only_after_exact_private_input_admission() {
    for &(key, target, initial, pages, closing, full, can_allocate, expected) in RASTER_CASES {
        let mut input = PreparedRenderInput {
            uploads: if full { vec![()] } else { Vec::new() },
            raster_producers: Vec::new(),
            limits: Limits { max_upload_items: 1 },
            preview_generation: target,
            can_allocate,
        };
        let producer = PreparedRasterProducer::new(key, initial, pages, closing);
        let result = input.try_admit_frame_raster_producer(producer);
        assert_eq!(result.is_ok(), expected, "{key}");
        match result {
            Ok(()) => {
                let owner = &input.raster_producers[0];
                assert_eq!(owner.key, key);
                assert_eq!(owner.frame_generation, Some(target));
                assert_eq!(owner.pages.as_ref().map(|pages| pages.frame_generation), Some(target));
            }
            Err((owner, _)) => {
                assert!(input.raster_producers.is_empty());
                assert_eq!(owner.key, key);
                assert_eq!(owner.frame_generation, initial);
                assert_eq!(owner.pages.as_ref().map(|pages| pages.frame_generation), pages);
            }
        }
    }
}
