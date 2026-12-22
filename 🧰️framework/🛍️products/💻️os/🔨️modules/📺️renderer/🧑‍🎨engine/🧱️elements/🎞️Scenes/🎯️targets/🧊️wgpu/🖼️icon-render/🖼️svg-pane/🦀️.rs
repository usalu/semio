//! 🖼️ Owns the exact SVG request and preview raster of each IconRender pane.

use std::{cell::RefCell, sync::Arc};

use semio_framework_async::CancelToken;
use semio_framework_pixels::RasterImage;
use semio_renderer_wgpu_contracts::RasterUploadRefusal;
use semio_renderer_wgpu_scene_state::RASTER_UPLOAD_BYTE_CAPACITY;

use super::icon_export::{asset::{IconExportAssetFault, IconExportAssetRequest}, preview::{preview_extent, IconSvgPreview}, request::IconRenderRequestFields, IconExportAssetInput, IconSvgRejected};

const PREVIEW_CAPACITY: usize = 16;
const RETRY_DELAYS_SECONDS: [f64; 4] = [0.25, 0.5, 1.0, 2.0];
const RESIDENCY_OBSERVATION_LIMIT: u8 = 2;
const RESIDENCY_RETRY_LIMIT: u8 = 2;

struct Request {
    original: Arc<String>,
    fields: Arc<IconRenderRequestFields>,
    asset: IconExportAssetInput,
    raster_key: String,
    pixels: (u32, u32),
    extent: Option<(u32, u32)>,
}

/// 🖼️ A committed preview raster and its pixel size, kept on screen while its successor is computed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Shown {
    pub key: String,
    pub width: u32,
    pub height: u32,
}

/// 📐️ The texture a request would be rasterized into for a pane of `pixels`.
fn raster_extent(fields: &IconRenderRequestFields, pixels: (u32, u32)) -> Option<(u32, u32)> {
    preview_extent(fields.width as u32 as f32, fields.height as u32 as f32, pixels, RASTER_UPLOAD_BYTE_CAPACITY).map(|extent| (extent.width, extent.height))
}

enum Work {
    Loading(IconExportAssetRequest),
    Retry(f64),
    Drawing(IconSvgPreview, CancelToken),
    Rejected(IconSvgRejected),
    Publishing(RasterImage),
    AwaitingResidency { misses: u8, size: (u32, u32) },
    Resident,
    Failed,
}

impl Work {
    fn cancel(&mut self) {
        match self {
            Self::Loading(load) => load.cancel(),
            Self::Drawing(_, cancel) => { cancel.cancel_now(); }
            _ => {}
        }
    }

    fn close_step(&mut self) -> bool {
        match self {
            Self::Loading(load) => load.close_step(),
            Self::Drawing(drawing, _) => drawing.close_step(),
            Self::Rejected(rejected) => rejected.close_step(),
            _ => true,
        }
    }
}

struct Pane {
    host: String,
    request: Option<Request>,
    work: Option<Work>,
    retiring: bool,
    retries: usize,
    residency_retries: u8,
    shown: Option<Shown>,
}

impl Pane {
    fn asset_failed(&mut self, now: f64, fault: IconExportAssetFault) -> Work {
        let Some(delay) = RETRY_DELAYS_SECONDS.get(self.retries).filter(|_| fault.is_retryable()) else { return Work::Failed };
        self.retries += 1;
        Work::Retry(now + delay)
    }

    fn paint(&self) -> Paint {
        let stale = self.shown.clone();
        match &self.work {
            Some(Work::Resident) if !self.retiring => stale.map_or(Paint::Rendering(None), Paint::Ready),
            Some(Work::Drawing(drawing, _)) if !self.retiring => match drawing.vector_progress().filter(|&(_, total)| total > 0) {
                Some((done, total)) => Paint::Drawing(done.saturating_mul(100) / total, stale),
                None => Paint::Rendering(stale),
            },
            Some(Work::Failed | Work::Rejected(_)) if !self.retiring => Paint::Failed,
            _ => Paint::Rendering(stale),
        }
    }
}

#[derive(Default)]
struct Previews {
    serial: u64,
    cursor: usize,
    panes: Vec<Pane>,
}

thread_local! {
    static PREVIEWS: RefCell<Previews> = RefCell::default();
}

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Paint {
    Rendering(Option<Shown>),
    Drawing(usize, Option<Shown>),
    Ready(Shown),
    Failed,
}

pub(super) fn existing(host: &str, json: &str) -> Option<(Arc<IconRenderRequestFields>, Paint)> {
    PREVIEWS.with_borrow(|previews| {
        let pane = previews.panes.iter().find(|pane| pane.host == host)?;
        let request = pane.request.as_ref().filter(|request| request.original.as_str() == json)?;
        Some((request.fields.clone(), pane.paint()))
    })
}

/// 👀️ Adopts the newest request and pane size of a host; a burst of changes leaves only the last one to compute.
pub(super) fn observe(host: &str, json: &str, pixels: (u32, u32)) -> Paint {
    let unchanged = PREVIEWS.with_borrow(|previews| {
        let pane = previews.panes.iter().find(|pane| pane.host == host)?;
        let request = pane.request.as_ref().filter(|request| request.original.as_str() == json)?;
        (request.pixels == pixels || request.extent == raster_extent(&request.fields, pixels)).then(|| pane.paint())
    });
    if let Some(paint) = unchanged {
        return paint;
    }
    let original = Arc::new(json.to_owned());
    let Ok(asset) = IconExportAssetInput::from_request(original.clone()) else {
        cancel(host);
        return Paint::Failed;
    };
    let Ok(fields) = serde_json::from_str::<IconRenderRequestFields>(asset.settings()) else {
        cancel(host);
        return Paint::Failed;
    };
    PREVIEWS.with_borrow_mut(|previews| {
        let pane = match previews.panes.iter().position(|pane| pane.host == host) {
            Some(index) => &mut previews.panes[index],
            None if previews.panes.len() < PREVIEW_CAPACITY => {
                previews.panes.push(Pane { host: host.into(), request: None, work: None, retiring: false, retries: 0, residency_retries: 0, shown: None });
                previews.panes.last_mut().unwrap()
            }
            None => return Paint::Failed,
        };
        let Some(serial) = previews.serial.checked_add(1) else { return Paint::Failed };
        previews.serial = serial;
        let extent = raster_extent(&fields, pixels);
        pane.request = Some(Request { original, fields: Arc::new(fields), asset, raster_key: format!("icon-svg-preview:{serial}"), pixels, extent });
        pane.retries = 0;
        pane.residency_retries = 0;
        pane.retiring = pane.work.is_some();
        if let Some(work) = &mut pane.work {
            work.cancel();
        }
        pane.paint()
    })
}

pub fn cancel(host: &str) {
    PREVIEWS.with_borrow_mut(|previews| {
        if let Some(pane) = previews.panes.iter_mut().find(|pane| pane.host == host) {
            pane.request = None;
            pane.retiring = true;
            if let Some(work) = &mut pane.work {
                work.cancel();
            }
        }
    });
}

pub fn close_step(host: Option<&str>) -> bool {
    PREVIEWS.with_borrow_mut(|previews| {
        let Some(index) = previews.panes.iter().position(|pane| host.is_none_or(|host| pane.host == host)) else { return true };
        let pane = &mut previews.panes[index];
        if let Some(work) = &mut pane.work {
            work.cancel();
            if !work.close_step() {
                return false;
            }
        }
        previews.panes.swap_remove(index);
        host.is_some()
    })
}

/// ⏳️ Whether a browser frame can advance the preview without an external completion.
#[cfg(any(test, target_arch = "wasm32"))]
pub fn has_pending() -> bool {
    PREVIEWS.with_borrow(|previews| previews.panes.iter().any(|pane| match &pane.work {
        Some(Work::Drawing(drawing, _)) => !drawing.waits_for_raster(),
        Some(Work::Loading(_) | Work::Retry(_) | Work::Resident | Work::Failed) => pane.retiring,
        _ => true,
    }))
}

/// ⏰️ Earliest recoverable asset retry on the host scheduler's monotonic clock.
pub fn retry_deadline() -> Option<f64> {
    PREVIEWS.with_borrow(|previews| previews.panes.iter().filter_map(|pane| match pane.work {
        Some(Work::Retry(due)) if !pane.retiring => Some(due),
        _ => None,
    }).min_by(f64::total_cmp))
}

/// 🚦️ What one unit of one pane achieved.
enum Turn {
    Advanced,
    Waiting,
    Idle,
}

impl Previews {
    fn turn(
        &mut self,
        now: f64,
        wake: Option<&semio_renderer_wgpu_host_base::RuntimeHostWaker>,
        publish: &mut impl FnMut(&str, &str, u32, u32, &mut Vec<u8>) -> Result<(), RasterUploadRefusal>,
    ) -> Turn {
        let index = self.cursor % self.panes.len();
        self.cursor = (index + 1) % self.panes.len();
        let pane = &mut self.panes[index];
        if pane.retiring {
            if pane.work.as_mut().is_some_and(|work| !work.close_step()) {
                return match &pane.work {
                    Some(Work::Drawing(drawing, _)) if drawing.waits_for_raster() => if wake.is_some() { Turn::Idle } else { Turn::Waiting },
                    _ => Turn::Advanced,
                };
            }
            pane.work = None;
            pane.retiring = false;
            if pane.request.is_none() {
                self.panes.swap_remove(index);
            }
            return Turn::Advanced;
        }
        if matches!(pane.work, Some(Work::Retry(due)) if now < due) {
            return Turn::Idle;
        }
        let request = pane.request.as_ref().expect("active pane has a request");
        let mut turn = Turn::Advanced;
        pane.work = Some(match pane.work.take() {
            None | Some(Work::Retry(_)) => match request.asset.open() {
                Ok(load) => Work::Loading(load),
                Err(fault) => pane.asset_failed(now, fault),
            },
            Some(Work::Loading(mut load)) => match load.take_ready() {
                Some(Ok(asset)) => {
                    pane.retries = 0;
                    let cancel = CancelToken::root_now();
                    match IconSvgPreview::new(request.asset.settings(), asset, cancel.clone(), RASTER_UPLOAD_BYTE_CAPACITY, request.pixels) {
                        Ok(drawing) => Work::Drawing(drawing.with_waker(wake.cloned()), cancel),
                        Err(rejected) => Work::Rejected(rejected),
                    }
                }
                Some(Err(fault)) => pane.asset_failed(now, fault),
                None => {
                    turn = Turn::Idle;
                    Work::Loading(load)
                }
            },
            Some(Work::Drawing(mut drawing, cancel)) => match drawing.advance() {
                Ok(Some(image)) => Work::Publishing(image),
                Ok(None) => {
                    if drawing.waits_for_raster() {
                        turn = if wake.is_some() { Turn::Idle } else { Turn::Waiting };
                    }
                    Work::Drawing(drawing, cancel)
                }
                Err(_) => {
                    if drawing.close_step() { Work::Failed } else { Work::Drawing(drawing, cancel) }
                }
            },
            Some(Work::Rejected(mut rejected)) => if rejected.close_step() { Work::Failed } else { Work::Rejected(rejected) },
            Some(Work::Publishing(mut image)) => match publish(&pane.host, &request.raster_key, image.width, image.height, &mut image.pixels) {
                Ok(()) => Work::AwaitingResidency { misses: 0, size: (image.width, image.height) },
                Err(RasterUploadRefusal::Busy) if !image.pixels.is_empty() => {
                    turn = Turn::Waiting;
                    Work::Publishing(image)
                }
                Err(_) => Work::Failed,
            },
            Some(work) => {
                turn = Turn::Idle;
                work
            }
        });
        turn
    }
}

/// ⏱️ Advances the panes one bounded unit after another for as long as `more` grants the caller's time slice, stopping once every pane only waits.
pub fn advance(
    now: f64,
    wake: Option<semio_renderer_wgpu_host_base::RuntimeHostWaker>,
    mut more: impl FnMut() -> bool,
    mut publish: impl FnMut(&str, &str, u32, u32, &mut Vec<u8>) -> Result<(), RasterUploadRefusal>,
) -> bool {
    PREVIEWS.with_borrow_mut(|previews| {
        let mut pending = false;
        let mut stalled = 0;
        while stalled < previews.panes.len() {
            match previews.turn(now, wake.as_ref(), &mut publish) {
                Turn::Advanced => stalled = 0,
                Turn::Waiting => stalled += 1,
                Turn::Idle => {
                    stalled += 1;
                    continue;
                }
            }
            pending = true;
            if !more() {
                break;
            }
        }
        pending
    })
}

/// 🔄️ Acknowledges the exact committed preview and bounds retries when a frame leaves it unowned.
pub fn reconcile(mut resident: impl FnMut(&str) -> bool) -> bool {
    PREVIEWS.with_borrow_mut(|previews| {
        let mut retry = false;
        for pane in &mut previews.panes {
            retry |= pane.retiring || pane.work.is_none();
            if pane.shown.as_ref().is_some_and(|shown| !resident(&shown.key)) && (pane.retiring || !matches!(pane.work, Some(Work::Resident))) {
                pane.shown = None;
            }
            if pane.retiring {
                continue;
            }
            let Some(request) = pane.request.as_ref() else { continue };
            match pane.work.as_mut() {
                Some(Work::AwaitingResidency { misses, size }) => {
                    if resident(&request.raster_key) {
                        pane.shown = Some(Shown { key: request.raster_key.clone(), width: size.0, height: size.1 });
                        pane.work = Some(Work::Resident);
                        retry = true;
                        continue;
                    }
                    *misses += 1;
                    if *misses < RESIDENCY_OBSERVATION_LIMIT {
                        retry = true;
                        continue;
                    }
                }
                Some(Work::Resident) if !resident(&request.raster_key) => pane.shown = None,
                _ => continue,
            }
            if pane.residency_retries < RESIDENCY_RETRY_LIMIT {
                pane.residency_retries += 1;
                pane.work = None;
            } else {
                pane.work = Some(Work::Failed);
            }
            retry = true;
        }
        retry
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const PIXELS: (u32, u32) = (64, 64);

    fn request(url: &str, drawing: serde_json::Value) -> String {
        serde_json::json!({
            "assetUrl": url, "format": "svg", "width": 64, "height": 64,
            "camera": {"position": [0,-5,0], "target": [0,0,0]},
            "drawing": drawing,
        }).to_string()
    }

    #[test]
    fn svg_pane_retry_lifecycle() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🧪️retry.json")).unwrap();
        let publish = |_: &str, _: &str, _: u32, _: u32, _: &mut Vec<u8>| panic!("no raster before a valid GLB");
        let mut now = 0.0;
        observe("retry", &request("/retry.glb", serde_json::json!({})), PIXELS);
        for delay in fixture["retryDelayMs"].as_array().unwrap() {
            assert!(advance(now, None, || false, publish));
            let mut owner = crate::asset_authority::take_next_renderer_asset().unwrap();
            let token = owner.token();
            owner.begin_close();
            crate::asset_authority::return_renderer_asset(owner).unwrap();
            assert!(crate::asset_authority::retire_cancelled_renderer_asset_step());
            super::super::icon_export::asset::reject(token, IconExportAssetFault::Transport { retryable: true });
            assert!(advance(now, None, || false, publish));
            now += delay.as_f64().unwrap() / 1000.0;
            assert_eq!(retry_deadline(), Some(now));
            assert!(!has_pending() && !advance(now - 0.001, None, || false, publish));
        }
        assert!(close_step(Some("retry")));
        assert!(retry_deadline().is_none() && !advance(now, None, || false, publish));
    }

    #[test]
    fn native_svg_pane_never_publishes_a_replaced_request() {
        let first = request("fixture.glb", serde_json::json!({"fill": true}));
        let next = request("fixture.glb", serde_json::json!({"fill": false, "hiddenLines": true}));
        let host = "fixture-host";
        let image = || RasterImage { width: 1, height: 1, pixels: vec![13, 49, 81, 128] };
        let finish_raster = || PREVIEWS.with_borrow_mut(|previews| {
            let pane = &mut previews.panes[0];
            pane.work = Some(Work::Publishing(image()));
            pane.request.as_ref().unwrap().raster_key.clone()
        });

        assert_eq!(observe(host, &first, PIXELS), Paint::Rendering(None));
        assert!(has_pending());
        let first_key = finish_raster();
        assert!(advance(0.0, None, || false, |_, key, _, _, pixels| {
            assert_eq!(key, first_key);
            assert_eq!(pixels.as_slice(), &[13, 49, 81, 128]);
            Err(RasterUploadRefusal::Busy)
        }));
        assert_eq!(observe(host, &next, PIXELS), Paint::Rendering(None));
        assert!(advance(0.0, None, || false, |_, _, _, _, _| panic!("superseded raster must retire")));
        let next_key = finish_raster();
        assert_ne!(first_key, next_key);
        assert!(advance(0.0, None, || false, |_, key, _, _, pixels| {
            assert_eq!(key, next_key);
            assert_eq!(std::mem::take(pixels), [13, 49, 81, 128]);
            Ok(())
        }));
        assert_eq!(observe(host, &next, PIXELS), Paint::Rendering(None));
        assert!(reconcile(|key| key == next_key));
        assert_eq!(observe(host, &next, PIXELS), Paint::Ready(Shown { key: next_key.clone(), width: 1, height: 1 }));
        assert!(!reconcile(|key| key == next_key));
        assert!(!has_pending());
        assert!(close_step(Some(host)));
        assert!(!advance(0.0, None, || false, |_, _, _, _, _| unreachable!()));
    }

    #[test]
    fn svg_pane_waits_for_exact_committed_raster_and_retries_boundedly() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("residency.json")).unwrap();
        assert_eq!(fixture["absenceLimit"], RESIDENCY_OBSERVATION_LIMIT);
        assert_eq!(fixture["maxRetries"], RESIDENCY_RETRY_LIMIT);
        let host = "residency-fixture";
        let request = request("fixture.glb", serde_json::json!({}));
        for case in fixture["cases"].as_array().unwrap() {
            assert_eq!(observe(host, &request, PIXELS), Paint::Rendering(None));
            let key = PREVIEWS.with_borrow_mut(|previews| {
                let pane = &mut previews.panes[0];
                pane.work = Some(Work::Publishing(RasterImage { width: 1, height: 1, pixels: vec![13, 49, 81, 128] }));
                pane.request.as_ref().unwrap().raster_key.clone()
            });
            assert!(advance(0.0, None, || false, |_, offered, _, _, pixels| {
                assert_eq!(offered, key);
                pixels.clear();
                Ok(())
            }));
            assert_eq!(observe(host, &request, PIXELS), Paint::Rendering(None));
            assert!(has_pending());
            for (observation, expected) in case["observations"].as_array().unwrap().iter().zip(case["outcomes"].as_array().unwrap()) {
                let resident_key = match observation.as_str().unwrap() {
                    "exact" => Some(key.as_str()),
                    "unrelated" => Some("unrelated-raster"),
                    _ => None,
                };
                assert!(reconcile(|query| Some(query) == resident_key));
                let state = PREVIEWS.with_borrow(|previews| match &previews.panes[0].work {
                    Some(Work::Resident) => "ready",
                    Some(Work::AwaitingResidency { .. }) => "rendering",
                    None => "retry",
                    _ => panic!("unexpected preview residency"),
                });
                assert_eq!(state, expected.as_str().unwrap());
            }
            assert!(close_step(Some(host)));
        }
        observe(host, &request, PIXELS);
        for retry in 0..=RESIDENCY_RETRY_LIMIT {
            PREVIEWS.with_borrow_mut(|previews| previews.panes[0].work = Some(Work::AwaitingResidency { misses: RESIDENCY_OBSERVATION_LIMIT - 1, size: (1, 1) }));
            assert!(reconcile(|_| false));
            PREVIEWS.with_borrow(|previews| {
                let pane = &previews.panes[0];
                assert_eq!(pane.residency_retries, (retry + 1).min(RESIDENCY_RETRY_LIMIT));
                assert_eq!(matches!(&pane.work, Some(Work::Failed)), retry == RESIDENCY_RETRY_LIMIT);
            });
        }
        assert_eq!(observe(host, &request, PIXELS), Paint::Failed);
        assert!(!has_pending());
        assert!(close_step(Some(host)));
    }

    #[test]
    fn svg_pane_keeps_the_last_drawing_while_a_burst_leaves_only_the_newest_request() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🧪️revalidate.json")).unwrap();
        let host = "revalidate-fixture";
        let pixels = |value: &serde_json::Value| (value[0].as_u64().unwrap() as u32, value[1].as_u64().unwrap() as u32);
        let view = |name: &serde_json::Value| request("fixture.glb", serde_json::json!({"visibleColor": name}));
        let first = view(&fixture["first"]);
        observe(host, &first, pixels(&fixture["pane"]));
        let key = PREVIEWS.with_borrow_mut(|previews| {
            previews.panes[0].work = Some(Work::Publishing(RasterImage { width: 1, height: 1, pixels: vec![13, 49, 81, 128] }));
            previews.panes[0].request.as_ref().unwrap().raster_key.clone()
        });
        assert!(advance(0.0, None, || false, |_, _, _, _, pixels| {
            pixels.clear();
            Ok(())
        }));
        assert!(reconcile(|query| query == key));
        let shown = Shown { key: key.clone(), width: 1, height: 1 };
        for name in fixture["burst"].as_array().unwrap() {
            assert_eq!(observe(host, &view(name), pixels(&fixture["pane"])), Paint::Rendering(Some(shown.clone())));
        }
        let newest = view(fixture["burst"].as_array().unwrap().last().unwrap());
        PREVIEWS.with_borrow(|previews| assert_eq!(previews.panes[0].request.as_ref().unwrap().original.as_str(), newest));
        let serial = PREVIEWS.with_borrow(|previews| previews.serial);
        assert_eq!(observe(host, &newest, pixels(&fixture["sameRasterPane"])), Paint::Rendering(Some(shown.clone())));
        assert_eq!(PREVIEWS.with_borrow(|previews| previews.serial), serial);
        observe(host, &newest, pixels(&fixture["smallerPane"]));
        assert_eq!(PREVIEWS.with_borrow(|previews| previews.serial), serial + 1);
        reconcile(|_| false);
        assert_eq!(existing(host, &newest).unwrap().1, Paint::Rendering(None));
        assert!(close_step(Some(host)));
    }
}
