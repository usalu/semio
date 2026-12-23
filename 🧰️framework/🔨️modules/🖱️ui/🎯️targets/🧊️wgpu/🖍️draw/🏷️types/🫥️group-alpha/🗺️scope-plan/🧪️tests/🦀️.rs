use super::*;

fn contract() -> serde_json::Value {
    serde_json::from_str(include_str!("🔣️.json")).unwrap()
}

fn pair(value: &serde_json::Value) -> [u32; 2] {
    serde_json::from_value(value.clone()).unwrap()
}

#[test]
fn scope_frames_cover_their_region_in_physical_pixels() {
    assert_eq!(contract()["step"].as_u64(), Some(u64::from(SCOPE_TEXTURE_STEP)));
    for row in contract()["frames"].as_array().unwrap() {
        let frame = scope_frame(serde_json::from_value(row["region"].clone()).unwrap(), row["dpr"].as_f64().unwrap() as f32, row["snapped"].as_bool().unwrap());
        assert_eq!(frame.origin, serde_json::from_value::<[f32; 2]>(row["origin"].clone()).unwrap(), "{row}");
        assert_eq!(frame.size, pair(&row["size"]), "{row}");
    }
}

#[test]
fn admission_lowers_the_resolution_before_the_budget_or_the_limit_is_passed() {
    for row in contract()["admissions"].as_array().unwrap() {
        let budget = row["budget"].as_u64().unwrap();
        let mut pool = ScopePool::new(budget, row["maxSide"].as_u64().unwrap() as u32);
        let size = pool.admit(pair(&row["full"]), pair(&row["backdrop"]), row["effect"].as_bool().unwrap());
        assert_eq!(size.map(|size| size.scale), row["scale"].as_f64().map(|scale| scale as f32), "{row}");
        if let Some(size) = size {
            assert_eq!(size.texture, pair(&row["texture"]), "{row}");
            assert!(u64::from(size.texture[0]) * u64::from(size.texture[1]) * 8 + size.reserved <= budget, "{row}");
        }
    }
}

#[test]
fn wide_filters_shrink_their_picture_and_gestures_shrink_it_further() {
    for row in contract()["filterFactors"].as_array().unwrap() {
        assert_eq!(scope_filter_factor(row["sigma"].as_f64().unwrap() as f32, row["interactive"].as_bool().unwrap()), row["factor"].as_u64().unwrap() as u32, "{row}");
    }
}

#[test]
fn a_filtered_picture_is_reused_stretched_or_filtered() {
    for row in contract()["pictures"].as_array().unwrap() {
        let expected = match row["use"].as_str().unwrap() {
            "reuse" => ScopePictureUse::Reuse,
            "stretch" => ScopePictureUse::Stretch,
            _ => ScopePictureUse::Filter,
        };
        assert_eq!(scope_picture_use(row["remembered"].as_u64(), row["wanted"].as_u64().unwrap(), row["settling"].as_bool().unwrap()), expected, "{row}");
    }
}

#[test]
fn nested_scopes_stay_inside_the_budget() {
    let budget = 8 << 20;
    let mut pool = ScopePool::new(budget, 8192);
    let mut scales = Vec::new();
    for _ in 0..8 {
        let size = pool.admit([1024, 1024], [256, 256], true).expect("every level still gets a picture");
        let (_, fresh) = pool.acquire(ScopeTextureKind::Surface, size.texture);
        assert!(fresh);
        assert!(pool.allocated_bytes() <= budget);
        scales.push(size.scale);
    }
    assert!(scales.windows(2).all(|levels| levels[1] <= levels[0]));
}

#[test]
fn sibling_scopes_reuse_one_texture_and_an_unused_frame_releases_it() {
    let mut pool = ScopePool::new(SCOPE_BUDGET_BYTES, 8192);
    let (first, fresh) = pool.acquire(ScopeTextureKind::Surface, [100, 100]);
    assert!(fresh);
    pool.release(first, None);
    assert_eq!(pool.acquire(ScopeTextureKind::Surface, [120, 90]), (first, false));
    pool.release(first, None);
    let (work, fresh) = pool.acquire(ScopeTextureKind::Work, [120, 90]);
    assert!(fresh && work != first);
    assert!(pool.end_frame().is_empty());
    let mut released = pool.end_frame();
    released.sort_unstable();
    assert_eq!(released, [first, work]);
    assert_eq!(pool.allocated_bytes(), 0);
}

#[test]
fn a_cached_picture_survives_until_the_budget_needs_it() {
    let mut pool = ScopePool::new(2 * 64 * 64 * 8, 8192);
    let (slot, _) = pool.acquire(ScopeTextureKind::Surface, [64, 64]);
    pool.release(slot, Some(7));
    pool.end_frame();
    assert_eq!(pool.cached(8), None);
    assert_eq!(pool.cached(7), Some(slot));
    pool.release(slot, Some(7));
    let (other, fresh) = pool.acquire(ScopeTextureKind::Surface, [64, 64]);
    assert!(fresh && other != slot, "a cached picture is not overwritten while the budget holds both");
    let (third, _) = pool.acquire(ScopeTextureKind::Surface, [64, 64]);
    assert_eq!(third, slot, "the budget evicts the cached picture");
    assert_eq!(pool.cached(7), None);
}
