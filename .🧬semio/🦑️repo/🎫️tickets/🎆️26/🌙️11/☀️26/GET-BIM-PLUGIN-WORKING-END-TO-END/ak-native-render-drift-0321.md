# ak native render drift — 03:21 UTC

Read-only in-memory review. No live source or stage was changed and no compilation was run. All hashes are SHA-256 of exact bytes. For each file the ak base was reconstructed by removing the sole live insertion and matched its `before` pin; pool-1 and pool-0 each match the ak `after` pin. Each merged candidate inserts that same live block before the unique anchor in the ak after bytes. Recheck all hashes and anchor uniqueness immediately before use.

## 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🎛️artifact-app-trait/🦀️.rs

- Base: `0f41b0ab57de94f1d1238c6052c1915d6d9189817cd597d13c3ec4026f70dd97`
- ak after: `e2c8495cecfa037184710da6dc585af73a545bcd992ef3231d302ab345032f90`
- Live: `01462ab918771ccc5602ebb39d33eba8b95dd6d04b4693afe0304d70db30b53f`
- Merged: `6f69cd8d2243be4874673786d1635b08b5d6de89a79abacba102213a602ff966`

Insert this exact live block before the unique anchor in ak after:

```rust
    /// 🪟️ Declares another attached window whose transient the body reads during rendering.
    fn render_window_transient_target<'a>(_body_key: &str, _view_state: &'a ViewModel) -> Option<(&'a str, &'static str)> { None }

```

Anchor:

```rust
    async fn render_with_request_context(
        owner: &ArtifactInstanceOperationOwnerHandle,
        body_key: &str,
```

## 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪟️surface/✏️artifact-editor-trait/🦀️.rs

- Base: `192f96a564ad707064c8cfa37003c0a9c23573ce7e5b2c18d6e6fc7fd3702fba`
- ak after: `6a3dbf6a580db8ba9779c6cebad64b883fb5fca2f32bee69d911764225f8b212`
- Live: `57214f8f45b3fe275303aac02b307ba3a6ec29c5d034d814e7d8a3bb78d21f23`
- Merged: `34b650a208ed7445459c59bbf806e1c2dde10b91bac6fdbf802ab56d75841dc8`

Insert this exact live block before the unique anchor in ak after:

```rust
    /// 🪟️ Declares another attached window whose transient the body reads during rendering.
    fn render_window_transient_target<'a>(_body_key: &str, _view_state: &'a ViewModel) -> Option<(&'a str, &'static str)> { None }

```

Anchor:

```rust
    fn render(body_key: &str, doc: &ArtifactView<'_, Self::Snapshot>, cfg: &ConfigView<'_, Self::Config>, view_state: &ViewModel) -> UiAssemblyResult<ComponentTree>;
    /// 🖼️ Renders against the same instance-retained operation owner used by typed jobs.
    fn render_with_instance_operation_owner(owner: &ArtifactInstanceOperationOwnerHandle, body_key: &str, doc: &ArtifactView<'_, Self::Snapshot>, cfg: &ConfigView<'_, Self::Config>, view_state: &ViewModel) -> UiAssemblyResult<ComponentTree> {
```

## 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪟️surface/🖊️editor-app/🦀️.rs

- Base: `40d3e933d18c5a9022a84de285e7fb1df1a47ae3a1c49d013fda78dc568d7463`
- ak after: `ea2eba30e54bc8e954422170ceac3b791a66eb230523f5281482c77fff2370ff`
- Live: `b410327c107d7a20db282dd0e698fea08ebea62fce3920f9c0cab03fb8562c4f`
- Merged: `92b826cf96d265077b74e141d0510e503ef2cb700878f61a58148f719cc48925`

Insert this exact live block before the unique anchor in ak after:

```rust
    fn render_window_transient_target<'a>(body_key: &str, view_state: &'a ViewModel) -> Option<(&'a str, &'static str)> {
        E::render_window_transient_target(body_key, view_state)
    }

```

Anchor:

```rust
    async fn render(body_key: &str, doc: &ArtifactView<'_, Self::Snapshot>, cfg: &ConfigView<'_, Self::Config>, view_state: &ViewModel) -> UiAssemblyResult<ComponentTree> {
        E::render(body_key, doc, cfg, view_state)
    }
```

## 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window/🫧️transient/🦀️.rs

- Base: `58fc7c1b695d62f6d4ca60375e604e26c8608a2445cdfb74ceb376eef0789efd`
- ak after: `12a959d379b0064803ed0e09434346c1485904562b10a21bc7678cb1dbb956ac`
- Live: `719075f456eba12e4e0ba9dcd24426ccd5422e78be1b27ffcd5f5aadfc5453d1`
- Merged: `1d0b4ab12bf6fc9698574348e196a9785b9e147c0004c06ee9c2831eeaff36b8`

Insert this exact live block before the unique anchor in ak after:

```rust
    /// 🖼️ Captures a declared render target only when its address and kind belong to this app's roster.
    pub fn capture_for_render(&mut self, view: &ViewModel, target: Option<(&str, &str)>) -> Result<Option<WindowTransientAuthority>, Fault> {
        let Some((id, kind)) = target else { return self.capture(Some(view)); };
        let window = view.window_instances.iter().find(|window| window.id == id)
            .ok_or_else(|| Fault::new(FaultOrigin::Framework, FaultCode::new("window-transient.render-target"), "render target is absent from the app window roster"))?;
        if window.window_kind_id != kind {
            return Err(Fault::new(FaultOrigin::Framework, FaultCode::new("window-transient.render-kind"), "render target has a different window kind"));
        }
        let scoped = view.scope_window_instance(id)
            .ok_or_else(|| Fault::new(FaultOrigin::Framework, FaultCode::new("window-transient.render-target"), "render target cannot be scoped"))?;
        self.capture(Some(&scoped))?.map(Some)
            .ok_or_else(|| Fault::new(FaultOrigin::Framework, FaultCode::new("window-transient.render-owner"), "render target has no registered transient owner"))
    }

```

Anchor:

```rust
    /// 📬️ Begins publishing `mutation` under the operation's captured `authority`; a refusal hands the mutation back.
    #[doc(hidden)]
    pub fn begin(&mut self, operation: semio_framework_job::OperationId, authority: &WindowTransientAuthority, mutation: WindowTransientMutation) -> Result<Box<dyn ErasedWindowTransientPublication>, RejectedWindowTransientEmission> {
```

The first three candidates retain ak tool refusal and history hooks and the live render-target declarations and forwarding. The transient candidate retains ak’s `#[retire_owned(laddered)]` on `WindowTransientAuthority` and the live cross-window capture method. The latter creates another authority through `capture`; retirement and lifetime behavior require review and tests. Disjoint text alone does not establish semantic or build correctness.
