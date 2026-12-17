//! 🧮 Full-surface target and packed scratch demand with cropped backdrop copies.
#[derive(Clone, Copy, Debug)]
pub enum Command { Begin, End { crop: Option<Rect> } }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rect { pub x: u32, pub y: u32, pub w: u32, pub h: u32 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Grant { pub bytes: u64, pub copy_bytes: u64, pub targets: u64 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Demand {
    pub peak_depth: u64, pub target_bytes: u64, pub scratch_bytes: u64,
    pub uniform_bytes: u64, pub header_bytes: u64, pub total_bytes: u64,
    pub copies: u64, pub copy_bytes: u64, pub scratch_extent: Option<(u32, u32)>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal { InvalidExtent, Unbalanced, Overflow, Grant }

/// ✂️ Clips an already resolved physical scissor to the actual attachment.
pub fn clip(rect: Rect, width: u32, height: u32) -> Option<Rect> {
    let x = rect.x.min(width);
    let y = rect.y.min(height);
    let end_x = rect.x.saturating_add(rect.w).min(width);
    let end_y = rect.y.saturating_add(rect.h).min(height);
    let w = end_x.checked_sub(x)?;
    let h = end_y.checked_sub(y)?;
    (w > 0 && h > 0).then_some(Rect { x, y, w, h })
}

/// 🧮 Measures the complete command stream before rendering or allocation.
pub fn plan(width: u32, height: u32, max_dimension: u32, pixel_bytes: u64,
            target_header: u64, scratch_header: u64, uniform_bytes: u64,
            uniform_header: u64, commands: &[Command], grant: Grant) -> Result<Demand, Refusal> {
    if width == 0 || height == 0 || width > max_dimension || height > max_dimension || pixel_bytes == 0 {
        return Err(Refusal::InvalidExtent);
    }
    let surface = u64::from(width).checked_mul(u64::from(height))
        .and_then(|v| v.checked_mul(pixel_bytes)).ok_or(Refusal::Overflow)?;
    let (mut depth, mut peak, mut copies, mut copy_bytes) = (0_u64, 0_u64, 0_u64, 0_u64);
    let (mut scratch_width, mut scratch_height) = (0_u32, 0_u32);
    for command in commands {
        match command {
            Command::Begin => { depth = depth.checked_add(1).ok_or(Refusal::Overflow)?; peak = peak.max(depth); }
            Command::End { crop } => {
                depth = depth.checked_sub(1).ok_or(Refusal::Unbalanced)?;
                if let Some(rect) = crop.and_then(|r| clip(r, width, height)) {
                    copies = copies.checked_add(1).ok_or(Refusal::Overflow)?;
                    scratch_width = scratch_width.max(rect.w);
                    scratch_height = scratch_height.max(rect.h);
                    let bytes = u64::from(rect.w).checked_mul(u64::from(rect.h))
                        .and_then(|v| v.checked_mul(pixel_bytes)).ok_or(Refusal::Overflow)?;
                    copy_bytes = copy_bytes.checked_add(bytes).ok_or(Refusal::Overflow)?;
                }
            }
        }
    }
    if depth != 0 { return Err(Refusal::Unbalanced); }
    let target_bytes = surface.checked_mul(peak).ok_or(Refusal::Overflow)?;
    let scratch_bytes = u64::from(scratch_width).checked_mul(u64::from(scratch_height))
        .and_then(|v| v.checked_mul(pixel_bytes)).ok_or(Refusal::Overflow)?;
    let uniform_bytes = if copies > 0 { uniform_bytes } else { 0 };
    let header_bytes = target_header.checked_mul(peak).and_then(|v| {
        if copies > 0 { v.checked_add(scratch_header)?.checked_add(uniform_header) } else { Some(v) }
    }).ok_or(Refusal::Overflow)?;
    let total_bytes = target_bytes.checked_add(scratch_bytes).and_then(|v| v.checked_add(uniform_bytes))
        .and_then(|v| v.checked_add(header_bytes)).ok_or(Refusal::Overflow)?;
    if total_bytes > grant.bytes || copy_bytes > grant.copy_bytes || peak > grant.targets { return Err(Refusal::Grant); }
    Ok(Demand { peak_depth: peak, target_bytes, scratch_bytes, uniform_bytes, header_bytes,
        total_bytes, copies, copy_bytes, scratch_extent: (copies > 0).then_some((scratch_width, scratch_height)) })
}
#[cfg(test)]
mod tests {
    use super::*;
    const G: Grant = Grant { bytes: u64::MAX, copy_bytes: u64::MAX, targets: u64::MAX };
    fn test(commands: &[Command], grant: Grant) -> Result<Demand, Refusal> {
        plan(10, 20, 100, 4, 8, 12, 16, 4, commands, grant)
    }
    #[test]
    fn nested_and_sequential_groups_share_peak_and_scratch() {
        use Command::*;
        let rect = Some(Rect { x: 8, y: 15, w: 10, h: 10 });
        let commands = [Begin, Begin, End { crop: rect }, End { crop: rect }, Begin, End { crop: rect }];
        let d = test(&commands, G).unwrap();
        assert_eq!(d, Demand { peak_depth: 2, target_bytes: 1600, scratch_bytes: 40, uniform_bytes: 16,
            header_bytes: 32, total_bytes: 1688, copies: 3, copy_bytes: 120, scratch_extent: Some((2,5)) });
        assert_eq!(test(&commands, Grant { bytes: 1687, ..G }), Err(Refusal::Grant));
        assert_eq!(test(&commands, Grant { copy_bytes: 119, ..G }), Err(Refusal::Grant));
        assert_eq!(test(&commands, Grant { targets: 1, ..G }), Err(Refusal::Grant));
        assert!(test(&commands, Grant { bytes: 1688, copy_bytes: 120, targets: 2 }).is_ok());
    }
    #[test]
    fn scratch_uses_independent_maxima() {
        use Command::*;
        let commands = [Begin, End { crop: Some(Rect { x: 0, y: 0, w: 10, h: 2 }) },
            Begin, End { crop: Some(Rect { x: 0, y: 0, w: 2, h: 20 }) }];
        let d = test(&commands, G).unwrap();
        assert_eq!(d.scratch_extent, Some((10, 20)));
        assert_eq!(d.scratch_bytes, 800);
        assert_eq!(d.copy_bytes, 240);
    }
    #[test]
    fn normal_empty_invalid_and_overflow() {
        use Command::*;
        let d = test(&[Begin, End { crop: None }], G).unwrap();
        assert_eq!((d.total_bytes, d.copy_bytes, d.scratch_extent), (808, 0, None));
        assert_eq!(test(&[], G).unwrap().total_bytes, 0);
        assert_eq!(test(&[End { crop: None }], G), Err(Refusal::Unbalanced));
        assert_eq!(test(&[Begin], G), Err(Refusal::Unbalanced));
        assert_eq!(plan(0, 1, 100, 4, 0, 0, 0, 0, &[], G), Err(Refusal::InvalidExtent));
        assert_eq!(plan(101, 1, 100, 4, 0, 0, 0, 0, &[], G), Err(Refusal::InvalidExtent));
        assert_eq!(plan(u32::MAX, u32::MAX, u32::MAX, 4, 0, 0, 0, 0, &[], G), Err(Refusal::Overflow));
        assert_eq!(plan(1, 1, 1, 1, u64::MAX, 0, 0, 0, &[Begin, Begin, End { crop: None }, End { crop: None }], G), Err(Refusal::Overflow));
        assert_eq!(clip(Rect { x: u32::MAX, y: 0, w: 10, h: 1 }, 10, 20), None);
        assert_eq!(clip(Rect { x: 8, y: 15, w: u32::MAX, h: u32::MAX }, 10, 20), Some(Rect { x: 8, y: 15, w: 2, h: 5 }));
    }
}
