//! 🧷 Carries one fully checked route while the exact derived Dock view stays borrowed.

/// 📌 Borrows the exact view, path, id and input bounds used by the completed probe.
pub struct DockRouteWitness<'a> {
    view: &'a DockState,
    path: &'a [usize],
    window_id: &'a str,
    bounds: Rect,
    body: Rect,
}

impl<'a> DockRouteWitness<'a> {
    /// 🪟 Returns the exact immutable derived view.
    pub fn view(&self) -> &'a DockState { self.view }
    /// 🧭 Returns the requested route within that view.
    pub fn path(&self) -> &'a [usize] { self.path }
    /// 🔑 Returns the active member window id.
    pub fn window_id(&self) -> &'a str { self.window_id }
    /// 📐 Returns the input geometry and solved full-bleed body.
    pub fn geometry(&self) -> (Rect, Rect) { (self.bounds, self.body) }
}

pub enum DockRouteCustodyStep<'a> { Blocked, Pending, Complete(Option<DockRouteWitness<'a>>) }

/// 🧮 Validates geometry, active id and exact membership without copying the owner.
pub struct DockRouteCustody<'a> {
    view: &'a DockState,
    path: &'a [usize],
    window_id: &'a str,
    bounds: Rect,
    probe: DockWindowRouteProbe<'a>,
}

impl<'a> DockRouteCustody<'a> {
    /// 🌱 Borrows the concrete derived render view and requested input.
    pub fn new(view: &'a DockState, bounds: Rect, path: &'a [usize], window_id: &'a str) -> Self {
        Self { view, path, window_id, bounds, probe: DockWindowRouteProbe::new(view, bounds, path, window_id) }
    }

    /// 💳 Pays for each bounded geometry, string or tab inspection.
    pub fn step<E>(&mut self, pay: impl FnOnce() -> Result<bool, E>) -> Result<DockRouteCustodyStep<'a>, E> {
        match self.probe.step(pay)? {
            DockWindowRouteStep::Blocked => Ok(DockRouteCustodyStep::Blocked),
            DockWindowRouteStep::Pending => Ok(DockRouteCustodyStep::Pending),
            DockWindowRouteStep::Complete(route) => {
                let witness = route.filter(|route| route.active_matches && route.member && route.active_nonempty)
                    .map(|route| DockRouteWitness { view:self.view, path:self.path, window_id:self.window_id, bounds:self.bounds, body:route.body });
                Ok(DockRouteCustodyStep::Complete(witness))
            }
        }
    }
}
