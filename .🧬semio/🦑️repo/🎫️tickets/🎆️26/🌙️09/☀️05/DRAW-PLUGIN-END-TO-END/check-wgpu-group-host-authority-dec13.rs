use measure::{Config, Cursor, Group, Rect, Space};
use std::task::{Context, Poll, Waker};

#[derive(Default)]
struct MockGpu {
    grant: Option<(u64, u64, u64)>,
    fail: bool,
}

impl MockGpu {
    fn configure_prepared_groups(&mut self, bytes: u64, copy_bytes: u64, targets: u64) -> Result<(), String> {
        if self.fail {
            return Err("device policy refused".into());
        }
        assert!(self.grant.replace((bytes, copy_bytes, targets)).is_none());
        Ok(())
    }
}

fn js_error(code: &str, detail: &str) -> String {
    format!("{code}: {detail}")
}

fn ready<T>(future: impl Future<Output = T>) -> T {
    let mut future = std::pin::pin!(future);
    let mut context = Context::from_waker(Waker::noop());
    let Poll::Ready(value) = future.as_mut().poll(&mut context) else {
        panic!("host fixture future did not complete");
    };
    value
}

#[test]
fn native_and_worker_install_the_same_policy_before_exposing_gpu() {
    assert_eq!(ready(native_grant(std::future::ready(Ok(MockGpu::default())))).unwrap().grant, Some(EXPECTED_GRANT));
    assert_eq!(browser_grant(MockGpu::default()).unwrap().grant, Some(EXPECTED_GRANT));
    let refused = || MockGpu { fail: true, ..MockGpu::default() };
    assert_eq!(ready(native_grant(std::future::ready(Ok(refused())))).err().as_deref(), Some("device policy refused"));
    assert_eq!(browser_grant(refused()).err().as_deref(), Some("gpu-group-attachments: device policy refused"));
}

#[test]
fn physical_extent_and_copy_volume_use_independent_bounded_grants() {
    let product = semio_renderer_wgpu_host_base::FRAME_GROUP_ATTACHMENT_GRANT;
    let grant = measure::Grant { bytes: product.bytes, copy_bytes: product.copy_bytes, targets: product.targets };
    assert_eq!((grant.bytes, grant.copy_bytes, grant.targets), EXPECTED_GRANT);
    for &(width, height, depth, sequences, expected) in CASES {
        let config = Config {
            width, height, max_dimension: 8192, pixel_bytes: 4, target_header: 16,
            scratch_header: 0, uniform_bytes: 16, uniform_header: 0,
        };
        let mut cursor = Cursor::new(config, 1.0).unwrap();
        let mut layers = Vec::new();
        for index in 0..sequences {
            let start = layers.len();
            for level in 1..=depth {
                layers.push(Some(Group {
                    identity: (index as u64) << 8 | u64::from(level),
                    depth: level, begin: true, bounds: Rect { x: 0, y: 0, w: width, h: height },
                    blend: 0, space: Space::CanvasSrgb, isolated: true, alpha_bits: 1.0f32.to_bits(),
                }));
            }
            for level in (1..depth).rev() {
                let template = layers[start + usize::from(level) - 1].unwrap();
                layers.push(Some(Group { begin: false, ..template }));
            }
            layers.push(None);
        }
        for (index, group) in layers.iter().enumerate() {
            cursor.ingest(index, *group, |source| layers[source as usize]).unwrap();
        }
        assert_eq!(cursor.finish(grant).ok().map(|demand| demand.total_bytes), expected, "{width}×{height} at depth {depth}, {sequences} sequences");
    }
}
