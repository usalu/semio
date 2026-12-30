#[cfg(test)]
mod adam7_cold_owner_tests {
    use super::*;

    #[test]
    fn cold_adam7_moves_its_raster_and_streamed_rows_stay_queued() {
        let png: &[u8] = &[137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 0, 1, 0, 0, 0, 1, 8, 6, 0, 0, 1, 104, 18, 244, 31, 0, 0, 0, 9, 112, 72, 89, 115, 0, 0, 3, 232, 0, 0, 3, 232, 1, 181, 123, 82, 107, 0, 0, 0, 13, 73, 68, 65, 84, 120, 218, 99, 96, 96, 96, 96, 0, 0, 0, 5, 0, 1, 122, 168, 87, 80, 0, 0, 0, 0, 73, 69, 78, 68, 174, 66, 96, 130];
        let mut cold = PngScanlineDecoder::from_vec_with_pixel_limit(png.to_vec(), 1).unwrap();
        let address = match &cold.rows {
            PngScanlineSource::Whole { pixels, next_y: 0 } => pixels.as_ptr(),
            _ => panic!("cold interlaced raster is not owned"),
        };
        let pixels = cold.take_interlaced_pixels().unwrap();
        assert_eq!(pixels.as_ptr(), address);
        assert_eq!(pixels, [0, 0, 0, 0]);
        assert!(cold.take_interlaced_pixels().is_none());
        assert_eq!(cold.step(1).unwrap(), PngScanlineStep::Done);
        let mut rows = PngScanlineDecoder::from_vec(png.to_vec()).unwrap();
        assert!(matches!(rows.rows, PngScanlineSource::Queued(_)));
        assert_eq!(rows.step(1).unwrap(), PngScanlineStep::Row(vec![0, 0, 0, 0]));
        assert_eq!(rows.step(1).unwrap(), PngScanlineStep::Done);
        assert!(PngScanlineDecoder::from_vec_with_pixel_limit(png.to_vec(), 0).is_err());
    }
}
