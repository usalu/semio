//! 🎚️ `s.gis.gismap` 👁️viewer/🎭️modes/👁️view/🪟️windows/🗺️map/🎚️config state-lane mutation case — Rust adapter.
//!
//! Recorded no-oracle decision `gis-gismap-1-any-viewer-view-map-config-state-lane-semantics`: the runner dispatches no oracle role, so every law is asserted inside
//! the subject handlers through `semio_repo_test_host::law::vector` over the report of this crate's
//! production bridge `gis_map_viewer_window_config_mutation_report_json`. The oracle handlers answer with the committed after- and before-snapshots read
//! literally, so the reference side exists the moment a second producer does. Handlers are registered by Scenario
//! Outline base id and read their kind from the row.

use semio_repo_test_host::{parse_json, Adapter, Context, Outcome};
use semio_repo_test_host::law::vector::Vector;

//#region 🔖️Vectors
/// 🧫️ Reads one committed case folder of `👁️viewer/🎭️modes/👁️view/🪟️windows/🗺️map/🎚️config/🧫️fixtures` literally.
macro_rules! committed {
    ($case:literal, $observable:literal) => {
        Vector {
            before: include_str!(concat!("../../👁️viewer/🎭️modes/👁️view/🪟️windows/🗺️map/🎚️config/🧪️tests/🧫️fixtures/", $case, "/📸️snapshot/⬅️before/🔣️.json")),
            mutation: include_str!(concat!("../../👁️viewer/🎭️modes/👁️view/🪟️windows/🗺️map/🎚️config/🧪️tests/🧫️fixtures/", $case, "/🦠️mutation/🔣️.json")),
            after: include_str!(concat!("../../👁️viewer/🎭️modes/👁️view/🪟️windows/🗺️map/🎚️config/🧪️tests/🧫️fixtures/", $case, "/📸️snapshot/➡️after/🔣️.json")),
            diff: include_str!(concat!("../../👁️viewer/🎭️modes/👁️view/🪟️windows/🗺️map/🎚️config/🧪️tests/🧫️fixtures/", $case, "/🔺️diff/🔣️.json")),
            outcome: include_str!(concat!("../../👁️viewer/🎭️modes/👁️view/🪟️windows/🗺️map/🎚️config/🧪️tests/🧫️fixtures/", $case, "/🎯️outcome/🔣️.json")),
            observable: $observable,
        }
    };
}

/// 🧫️ The committed applied vector of one kind.
fn vector(kind: &str) -> Result<Vector, String> {
    Ok(match kind {
        "set-camera" => committed!("🎥️set-camera/✅️ok", true),
        "set-layer-visibility" => committed!("👁️set-layer-visibility/✅️ok", true),
        "set-render-mode" => committed!("🖼️set-render-mode/✅️ok", true),
        "set-vector-style" => committed!("🎨️set-vector-style/✅️ok", true),
        "set-lod-mode" => committed!("🔽️set-lod-mode/✅️ok", true),
        "set-layer-order" => Vector {
            before: include_str!("../../👁️viewer/🎭️modes/👁️view/🪟️windows/🗺️map/🎚️config/🧪️tests/🧫️fixtures/↕️set-layer-order/✅️ok/📸️snapshot/⬅️before/🔣️.json"),
            mutation: include_str!("../../👁️viewer/🎭️modes/👁️view/🪟️windows/🗺️map/🎚️config/🧪️tests/🧫️fixtures/↕️set-layer-order/✅️ok/🦠️mutation/🔣️.json"),
            after: include_str!("../../👁️viewer/🎭️modes/👁️view/🪟️windows/🗺️map/🎚️config/🧪️tests/🧫️fixtures/↕️set-layer-order/✅️ok/📸️snapshot/➡️after/🔣️.json"),
            diff: include_str!("../../👁️viewer/🎭️modes/👁️view/🪟️windows/🗺️map/🎚️config/🧪️tests/🧫️fixtures/↕️set-layer-order/✅️ok/🔺️diff/🔣️.json"),
            outcome: include_str!("../../👁️viewer/🎭️modes/👁️view/🪟️windows/🗺️map/🎚️config/🧪️tests/🧫️fixtures/↕️set-layer-order/✅️ok/🎯️outcome/🔣️.json"),
            observable: true,
        },
        other => return Err(format!("no committed vector for {other:?}")),
    })
}

/// 🟰️ The committed no-op vector of one kind: its before-snapshot already holds the value the mutation sets.
fn kept(kind: &str) -> Result<Vector, String> {
    Ok(match kind {
        "set-camera" => committed!("🎥️set-camera/🟰️nop", false),
        "set-layer-visibility" => committed!("👁️set-layer-visibility/🟰️nop", false),
        "set-render-mode" => committed!("🖼️set-render-mode/🟰️nop", false),
        "set-vector-style" => committed!("🎨️set-vector-style/🟰️nop", false),
        "set-lod-mode" => committed!("🔽️set-lod-mode/🟰️nop", false),
        "set-layer-order" => Vector {
            before: include_str!("../../👁️viewer/🎭️modes/👁️view/🪟️windows/🗺️map/🎚️config/🧪️tests/🧫️fixtures/↕️set-layer-order/🟰️nop/📸️snapshot/⬅️before/🔣️.json"),
            mutation: include_str!("../../👁️viewer/🎭️modes/👁️view/🪟️windows/🗺️map/🎚️config/🧪️tests/🧫️fixtures/↕️set-layer-order/🟰️nop/🦠️mutation/🔣️.json"),
            after: include_str!("../../👁️viewer/🎭️modes/👁️view/🪟️windows/🗺️map/🎚️config/🧪️tests/🧫️fixtures/↕️set-layer-order/🟰️nop/📸️snapshot/➡️after/🔣️.json"),
            diff: include_str!("../../👁️viewer/🎭️modes/👁️view/🪟️windows/🗺️map/🎚️config/🧪️tests/🧫️fixtures/↕️set-layer-order/🟰️nop/🔺️diff/🔣️.json"),
            outcome: include_str!("../../👁️viewer/🎭️modes/👁️view/🪟️windows/🗺️map/🎚️config/🧪️tests/🧫️fixtures/↕️set-layer-order/🟰️nop/🎯️outcome/🔣️.json"),
            observable: false,
        },
        other => return Err(format!("no committed no-op vector for {other:?}")),
    })
}
//#endregion 🔖️Vectors

//#region 🔖️Oracle
fn literal(text: &str) -> Result<Outcome, String> {
    Ok(Outcome::with_raw(text.as_bytes().to_vec(), parse_json(text)?))
}

fn mutate_oracle(ctx: &Context) -> Result<Outcome, String> {
    literal(vector(ctx.row()?)?.after)
}

fn inverse_oracle(ctx: &Context) -> Result<Outcome, String> {
    literal(vector(ctx.row()?)?.before)
}

fn keep_oracle(ctx: &Context) -> Result<Outcome, String> {
    literal(kept(ctx.row()?)?.after)
}
//#endregion 🔖️Oracle

//#region 🔖️Subject
#[cfg(feature = "sut")]
mod subject {
    use super::*;
    use semio_repo_test_host::law::vector;
    use semio_s_artifact_gis_gismap::viewer::gismap::modes::view::windows::map::config::io::text::mutations::gis_map_viewer_window_config_mutation_report_json;

    fn report(committed: &Vector) -> Result<String, String> {
        gis_map_viewer_window_config_mutation_report_json(committed.before, committed.mutation, committed.after)
    }

    pub fn mutate(ctx: &Context) -> Result<Outcome, String> {
        let kind = ctx.row()?;
        let committed = vector(kind)?;
        let applied = vector::mutate(kind, &report(&committed)?, &committed)?;
        Ok(Outcome::with_raw(applied.to_string().into_bytes(), applied))
    }

    pub fn inverse(ctx: &Context) -> Result<Outcome, String> {
        let kind = ctx.row()?;
        let restored = vector::inverse(kind, &report(&vector(kind)?)?).expect("valid retained mutation inverse fixture")?;
        Ok(Outcome::with_raw(restored.to_string().into_bytes(), restored))
    }

    pub fn keep(ctx: &Context) -> Result<Outcome, String> {
        let kind = ctx.row()?;
        let committed = kept(kind)?;
        let unchanged = vector::mutate(kind, &report(&committed)?, &committed)?;
        Ok(Outcome::with_raw(unchanged.to_string().into_bytes(), unchanged))
    }
}
//#endregion 🔖️Subject

//#region 🔖️Registration
/// 🧭️ Registration entry point the generated host calls.
pub fn adapter() -> Adapter {
    let mut built = Adapter::new("rust").oracle("mutate", mutate_oracle).oracle("inverse", inverse_oracle).oracle("keep", keep_oracle);
    #[cfg(feature = "sut")]
    {
        built = built.subject("mutate", subject::mutate).subject("inverse", subject::inverse).subject("keep", subject::keep);
    }
    built
}
//#endregion 🔖️Registration
