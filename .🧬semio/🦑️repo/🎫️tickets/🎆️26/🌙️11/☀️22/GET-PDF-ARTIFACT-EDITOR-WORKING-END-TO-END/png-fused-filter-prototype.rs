fn accumulate_scores(cur: &[u8], prev: Option<&[u8]>, bpp: usize, columns: std::ops::Range<usize>, scores: &mut [i64; 5]) {
    for x in columns {
        let value = cur[x];
        let left = if x >= bpp { cur[x - bpp] } else { 0 };
        let above = prev.map_or(0, |row| row[x]);
        let corner = if x >= bpp { prev.map_or(0, |row| row[x - bpp]) } else { 0 };
        let average = ((u16::from(left) + u16::from(above)) / 2) as u8;
        let filtered = [value, value.wrapping_sub(left), value.wrapping_sub(above), value.wrapping_sub(average), value.wrapping_sub(paeth(left, above, corner))];
        for (sum, byte) in scores.iter_mut().zip(filtered) {
            *sum += i64::from((byte as i8).unsigned_abs());
        }
    }
}

fn fused_filter(cur: &[u8], prev: Option<&[u8]>, bpp: usize, out: &mut [u8]) -> u8 {
    let mut scores = [0; 5];
    accumulate_scores(cur, prev, bpp, 0..cur.len(), &mut scores);
    let kind = (0..5).min_by_key(|index| scores[*index]).unwrap_or(0) as u8;
    if kind == 0 { out.copy_from_slice(cur); } else { filter_row(kind, cur, prev, bpp, out); }
    kind
}
