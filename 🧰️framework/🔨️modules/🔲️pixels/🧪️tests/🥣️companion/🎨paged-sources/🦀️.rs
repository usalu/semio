//! 🧪️ Paged and contiguous raster leases share exact RGBA and source identity semantics.
use semio_framework_pixels::{PagedRaster,RasterImage,retirement::{PagedRasterLease,RasterLease,RasterSourceLease}};
use std::sync::Arc;

#[test]
fn paged_and_contiguous_sources_match_across_the_physical_leaf_boundary() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let width = fixture["width"].as_u64().unwrap() as u32;
    let height = fixture["height"].as_u64().unwrap() as u32;
    let multipliers: Vec<usize> = serde_json::from_value(fixture["multipliers"].clone()).unwrap();
    let offsets: Vec<usize> = serde_json::from_value(fixture["offsets"].clone()).unwrap();
    let samples: Vec<[u8; 4]> = (0..width as usize * height as usize).map(|i| std::array::from_fn(|c| ((i * multipliers[c] + offsets[c]) % 256) as u8)).collect();
    let pixels: Vec<u8> = samples.iter().flat_map(|pixel| pixel.iter().copied()).collect();
    let paged = Arc::new(PagedRaster { width, height, samples: samples.iter().copied().collect() });
    let seam = paged.samples.contiguous_at(0).unwrap().len();
    assert!(seam > 0 && seam < samples.len(), "fixture must cross a real sample leaf");
    assert_eq!(paged.samples.contiguous_at(seam).unwrap()[0], samples[seam]);
    let contiguous = Arc::new(RasterImage { width, height, pixels });
    let page_source = RasterSourceLease::Paged(PagedRasterLease(Arc::clone(&paged)));
    let flat_source = RasterSourceLease::Contiguous(RasterLease(Arc::clone(&contiguous)));
    let other_page = RasterSourceLease::Paged(PagedRasterLease(Arc::new(PagedRaster { width, height, samples: samples.iter().copied().collect() })));
    let same_page = page_source.clone();
    let same_flat = flat_source.clone();
    assert!(page_source.same_owner(&same_page));
    assert!(flat_source.same_owner(&same_flat));
    assert!(!page_source.same_owner(&flat_source));
    assert!(!page_source.same_owner(&other_page));
    assert_eq!((page_source.width(),page_source.height(),page_source.byte_len()), (width,height,samples.len()*4));
    assert_eq!((flat_source.width(),flat_source.height(),flat_source.byte_len()), (width,height,samples.len()*4));
    for (index, expected) in fixture["checks"].as_array().unwrap().iter().zip(fixture["expected"].as_array().unwrap()) {
        let index = index.as_u64().unwrap() as usize;
        let expected: [u8; 4] = serde_json::from_value(expected.clone()).unwrap();
        assert_eq!(page_source.rgba(index), Some(expected));
        assert_eq!(flat_source.rgba(index), Some(expected));
    }
    for index in 0..samples.len() { assert_eq!(page_source.rgba(index), flat_source.rgba(index)); }
    assert_eq!(page_source.rgba(samples.len()), None);
    assert_eq!(flat_source.rgba(samples.len()), None);
    crate::retirement::tests::drain(other_page);
    crate::retirement::tests::drain(same_page);
    crate::retirement::tests::drain(page_source);
    crate::retirement::tests::drain(same_flat);
    crate::retirement::tests::drain(flat_source);
    crate::retirement::tests::drain(PagedRasterLease(paged));
    crate::retirement::tests::drain(RasterLease(contiguous));
}
