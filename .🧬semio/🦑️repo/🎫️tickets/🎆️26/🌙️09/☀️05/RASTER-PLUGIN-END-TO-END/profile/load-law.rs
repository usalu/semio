//! 🚚️ Loads an added image through the cursor the Raster plugin uses, quoted as a document load quotes
//! it, and counts the turns: the quick check before a site build. Built and run by `load-law.py`.

use semio_framework_value::RetainedCloneGrant;
use semio_os_kernel::{original_receiving::{receive_as_hydration, ReceivingStock}, OpBinary};
use semio_s_artifact_raster_raster_model::{retire_raster_value_cold, semio_image_from_rgba8, RasterImagePayload};
use semio_s_artifact_raster_raster_mutations::text::raster_mutation_to_dsl;
use semio_s_artifact_raster_raster_mutations::RasterMutation;
use semio_s_artifact_raster_raster_mutations_pixels::add_layer_asset;

/// 📊️ Bytes the program ever asked the allocator for and ever gave back, as physical witness beside the receipts.
struct Counted;
static TAKEN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static GIVEN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
unsafe impl std::alloc::GlobalAlloc for Counted {
    unsafe fn alloc(&self, layout: std::alloc::Layout) -> *mut u8 {
        TAKEN.fetch_add(layout.size() as u64, std::sync::atomic::Ordering::Relaxed);
        std::alloc::System.alloc(layout)
    }
    unsafe fn dealloc(&self, pointer: *mut u8, layout: std::alloc::Layout) {
        GIVEN.fetch_add(layout.size() as u64, std::sync::atomic::Ordering::Relaxed);
        std::alloc::System.dealloc(pointer, layout)
    }
}
#[global_allocator]
static ALLOCATOR: Counted = Counted;

fn main() {
    let lend = |items, bytes| RetainedCloneGrant { maximum_items: items, maximum_copy_bytes: bytes, maximum_capacity_bytes: bytes, maximum_release_bytes: bytes, maximum_depth: 128 };
    let stock = ReceivingStock { stock: lend(1 << 30, 1 << 31), quantum: RetainedCloneGrant { maximum_capacity_bytes: 1 << 26, maximum_release_bytes: 1 << 26, ..lend(4096, 1 << 18) }, fuel: 1 << 40 };
    let sides: Vec<u32> = std::env::args().skip(1).map(|side| side.parse().expect("a side in pixels")).collect();
    for side in if sides.is_empty() { vec![2048, 3464] } else { sides } {
        let pixels: Vec<u8> = (0..side as usize * side as usize * 4).map(|index| (index * 31 + 7) as u8).collect();
        let pages = pixels.len().div_ceil(65_536);
        let pixels_bytes = pixels.len();
        let image = semio_image_from_rgba8(side, side, pixels);
        let wallet = RetainedCloneGrant { maximum_depth: 64, ..lend(1, 1 << 20) };
        let asset = RasterImagePayload::from_owned(image, wallet).result.unwrap_or_else(|(error, _)| panic!("{error}")).0;
        let expected = RasterMutation::AddLayerAsset(add_layer_asset::AddLayerAsset { asset_id: "load-law".into(), asset });
        let original = raster_mutation_to_dsl(&expected);
        let source = original.encode_op().expect("authored Raster binary");
        println!("LOAD {side}x{side} start pages={pages}");
        let started = std::time::Instant::now();
        let (taken, given) = (TAKEN.load(std::sync::atomic::Ordering::Relaxed), GIVEN.load(std::sync::atomic::Ordering::Relaxed));
        let (received, turns) = receive_as_hydration::<RasterMutation>(&source, (0, source.len()), stock).unwrap_or_else(|error| panic!("{side}x{side}: {}", error.message()));
        let millis = started.elapsed().as_millis();
        println!("HEAP {side} allocated={} freed={}", TAKEN.load(std::sync::atomic::Ordering::Relaxed) - taken, GIVEN.load(std::sync::atomic::Ordering::Relaxed) - given);
        assert!(received == expected, "{side}x{side} arrives changed");
        println!("LOAD {side}x{side} ok turns={turns} pages={pages} ms={millis}");
        // a turn moves at least one 4 KiB backing page; a load that moves less per turn has lost its runs
        assert!(turns <= pixels_bytes / 4096 + 400, "{side}x{side} takes {turns} turns for {pixels_bytes} bytes");
        for value in [received, expected] {
            retire_raster_value_cold(value).expect("retire loaded Raster image");
        }
        retire_raster_value_cold(original).expect("retire authored Raster image");
    }
}
