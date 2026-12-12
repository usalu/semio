//! 🔭️ Native execution of the shared overlapped-surface traces.
use super::*;
struct Ports {
    law: serde_json::Value,
    first: serde_json::Value,
    last: serde_json::Value,
    captures: usize,
    current: bool,
    attached: bool,
    target: Option<serde_json::Value>,
    events: Vec<String>,
}
impl Ports {
    fn step(&mut self, name: &str) -> Result<(), String> {
        self.events.push(name.into());
        if self.law["failure"].as_str() == Some(name) {
            return Err(name.into());
        }
        if self.law["staleAfter"].as_str() == Some(name) {
            self.current = false;
        }
        Ok(())
    }
}
impl OverlappedSurfacePreparation for Ports {
    type Archive = serde_json::Value;
    type Surface = u64;
    fn current(&self) -> bool {
        self.current
    }
    async fn capture(&mut self) -> Result<Self::Archive, String> {
        self.captures += 1;
        self.step(if self.captures == 1 { "capture" } else { "recapture" })?;
        Ok(if self.captures == 1 || !self.law["edited"].as_bool().unwrap_or(false) { self.first.clone() } else { self.last.clone() })
    }
    fn same(&self, before: &Self::Archive, after: &Self::Archive) -> bool {
        before == after
    }
    async fn create(&mut self) -> Result<Self::Surface, String> {
        self.step("create")?;
        Ok(17)
    }
    async fn restore(&mut self, surface: &Self::Surface, archive: &Self::Archive) -> Result<(), String> {
        assert_eq!(*surface, 17);
        self.step("restore")?;
        self.target = Some(archive.clone());
        Ok(())
    }
    async fn reconcile(&mut self, surface: &Self::Surface, archive: Self::Archive) -> Result<(), String> {
        assert_eq!(*surface, 17);
        self.step("reconcile")?;
        self.target = Some(archive);
        Ok(())
    }
    async fn attach(&mut self, surface: &Self::Surface) -> Result<(), String> {
        assert_eq!(*surface, 17);
        self.step("attach")?;
        self.attached = true;
        Ok(())
    }
    async fn release(&mut self, surface: Self::Surface) -> Result<(), String> {
        assert_eq!(surface, 17);
        self.events.push("release".into());
        self.target = None;
        self.attached = false;
        Ok(())
    }
}
#[test]
fn overlapped_preparation_commits_only_the_delta_and_refuses_stale_owners() {
    semio_framework_async::block_on(async {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
        for law in fixture["cases"].as_array().unwrap() {
            let mut ports = Ports { law: law.clone(), first: fixture["first"].clone(), last: fixture["last"].clone(), captures: 0, current: true, attached: false, target: None, events: Vec::new() };
            let ready = law["ready"].as_bool().unwrap();
            let prepared_expected = law["prepared"].as_bool().unwrap_or(true);
            let prepared = prepare_overlapped_surface(&mut ports).await;
            assert_eq!(prepared.is_ok(), prepared_expected, "{law}");
            if let Ok(mut prepared) = prepared {
                if law["abort"].as_bool().unwrap_or(false) {
                    prepared.abort(&mut ports).await.unwrap();
                } else {
                    let committed = prepared.commit(&mut ports).await;
                    assert_eq!(committed.is_ok(), ready, "{law}");
                    if ready {
                        let expected = if law["edited"].as_bool().unwrap_or(false) { &fixture["last"] } else { &fixture["first"] };
                        assert_eq!(ports.target.as_ref(), Some(expected), "{law}");
                    }
                }
            }
            assert_eq!(ports.attached, ready, "{law}");
            assert_eq!(serde_json::to_value(&ports.events).unwrap(), law["events"], "{law}");
        }
    });
}
