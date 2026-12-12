//! 📄️ Complete document preparation before publishing a replacement surface.
pub(crate) trait DocumentSurfacePreparation {
    type Archive;
    type Surface;
    fn current(&self) -> bool;
    async fn capture(&mut self) -> Result<Self::Archive, String>;
    async fn create(&mut self) -> Result<Self::Surface, String>;
    async fn restore(&mut self, surface: &Self::Surface, archive: Self::Archive) -> Result<(), String>;
    async fn attach(&mut self, surface: &Self::Surface) -> Result<(), String>;
    async fn release(&mut self, surface: Self::Surface) -> Result<(), String>;
}

/// 🔐️ Keeps capture before activation and releases an unpublished successor on every later refusal.
pub(crate) async fn prepare_document_surface<P: DocumentSurfacePreparation>(ports: &mut P) -> Result<P::Surface, String> {
    if !ports.current() {
        return Err("surface-document.predecessor-stale".into());
    }
    let archive = ports.capture().await?;
    if !ports.current() {
        return Err("surface-document.predecessor-stale".into());
    }
    let surface = ports.create().await?;
    let outcome = async {
        if !ports.current() {
            return Err("surface-document.predecessor-stale".into());
        }
        ports.restore(&surface, archive).await?;
        if !ports.current() {
            return Err("surface-document.predecessor-stale".into());
        }
        ports.attach(&surface).await?;
        if !ports.current() {
            return Err("surface-document.predecessor-stale".into());
        }
        Ok(())
    }
    .await;
    match outcome {
        Ok(()) => Ok(surface),
        Err(error) => match ports.release(surface).await {
            Ok(()) => Err(error),
            Err(release_error) => Err(format!("surface-document.preparation-and-release-failed: {error}; {release_error}")),
        },
    }
}

/// 🧵️ The Tasks-window row one transfer runs under: opened before the first capture, closed after the last step, and a person's cancel refuses the next step.
pub(crate) trait DocumentSurfaceTransfer: DocumentSurfacePreparation {
    fn open_task(&mut self);
    fn finish_task(&mut self);
    fn cancelled(&self) -> bool;
}

struct Guarded<'a, P>(&'a mut P);

impl<P: DocumentSurfaceTransfer> DocumentSurfacePreparation for Guarded<'_, P> {
    type Archive = P::Archive;
    type Surface = P::Surface;
    fn current(&self) -> bool {
        self.0.current()
    }
    async fn capture(&mut self) -> Result<Self::Archive, String> {
        self.0.capture().await
    }
    async fn create(&mut self) -> Result<Self::Surface, String> {
        if self.0.cancelled() {
            return Err("AbortError".into());
        }
        self.0.create().await
    }
    async fn restore(&mut self, surface: &Self::Surface, archive: Self::Archive) -> Result<(), String> {
        if self.0.cancelled() {
            return Err("AbortError".into());
        }
        self.0.restore(surface, archive).await
    }
    async fn attach(&mut self, surface: &Self::Surface) -> Result<(), String> {
        self.0.attach(surface).await
    }
    async fn release(&mut self, surface: Self::Surface) -> Result<(), String> {
        self.0.release(surface).await
    }
}

/// 📥️ Prepares the surface behind one progress row that is visible from the first step and ends however the preparation ends.
pub(crate) async fn transfer_document_surface<P: DocumentSurfaceTransfer>(ports: &mut P) -> Result<P::Surface, String> {
    ports.open_task();
    let outcome = prepare_document_surface(&mut Guarded(ports)).await;
    ports.finish_task();
    outcome
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
