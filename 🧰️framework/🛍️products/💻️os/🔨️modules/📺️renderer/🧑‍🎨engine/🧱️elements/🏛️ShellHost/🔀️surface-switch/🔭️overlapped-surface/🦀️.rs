//! 🔭️ A successor prepared in the background while the predecessor stays interactive, committed at the end.
pub(crate) trait OverlappedSurfacePreparation {
    type Archive;
    type Surface;
    fn current(&self) -> bool;
    async fn capture(&mut self) -> Result<Self::Archive, String>;
    fn same(&self, before: &Self::Archive, after: &Self::Archive) -> bool;
    async fn create(&mut self) -> Result<Self::Surface, String>;
    async fn restore(&mut self, surface: &Self::Surface, archive: &Self::Archive) -> Result<(), String>;
    async fn reconcile(&mut self, surface: &Self::Surface, archive: Self::Archive) -> Result<(), String>;
    async fn attach(&mut self, surface: &Self::Surface) -> Result<(), String>;
    async fn release(&mut self, surface: Self::Surface) -> Result<(), String>;
}

/// 🔭️ The prepared successor: `commit` runs after the predecessor is quiet and sealed, `abort` retires it unpublished.
pub(crate) struct PreparedSurface<P: OverlappedSurfacePreparation> {
    surface: Option<P::Surface>,
    first: P::Archive,
}

fn stale() -> String {
    "surface-document.predecessor-stale".into()
}

async fn release_after<P: OverlappedSurfacePreparation>(ports: &mut P, surface: P::Surface, error: String) -> String {
    match ports.release(surface).await {
        Ok(()) => error,
        Err(release_error) => format!("surface-document.preparation-and-release-failed: {error}; {release_error}"),
    }
}

/// 🔭️ Captures, creates and restores while the predecessor stays live; a refusal anywhere releases the successor.
pub(crate) async fn prepare_overlapped_surface<P: OverlappedSurfacePreparation>(ports: &mut P) -> Result<PreparedSurface<P>, String> {
    if !ports.current() {
        return Err(stale());
    }
    let first = ports.capture().await?;
    if !ports.current() {
        return Err(stale());
    }
    let surface = ports.create().await?;
    let restored = async {
        if !ports.current() {
            return Err(stale());
        }
        ports.restore(&surface, &first).await?;
        if !ports.current() {
            return Err(stale());
        }
        Ok(())
    }
    .await;
    match restored {
        Ok(()) => Ok(PreparedSurface { surface: Some(surface), first }),
        Err(error) => Err(release_after(ports, surface, error).await),
    }
}

impl<P: OverlappedSurfacePreparation> PreparedSurface<P> {
    /// 🔭️ Recaptures, reconciles only a changed delta, attaches; a refusal releases the successor.
    pub(crate) async fn commit(&mut self, ports: &mut P) -> Result<P::Surface, String> {
        let surface = self.surface.take().ok_or_else(|| "surface-document.prepared-settled".to_string())?;
        let committed = async {
            if !ports.current() {
                return Err(stale());
            }
            let last = ports.capture().await?;
            if !ports.current() {
                return Err(stale());
            }
            if !ports.same(&self.first, &last) {
                ports.reconcile(&surface, last).await?;
            }
            if !ports.current() {
                return Err(stale());
            }
            ports.attach(&surface).await?;
            if !ports.current() {
                return Err(stale());
            }
            Ok(())
        }
        .await;
        match committed {
            Ok(()) => Ok(surface),
            Err(error) => Err(release_after(ports, surface, error).await),
        }
    }

    /// 🔭️ Retires the unpublished successor; a settled preparation answers nothing.
    pub(crate) async fn abort(&mut self, ports: &mut P) -> Result<(), String> {
        match self.surface.take() {
            Some(surface) => ports.release(surface).await,
            None => Ok(()),
        }
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
