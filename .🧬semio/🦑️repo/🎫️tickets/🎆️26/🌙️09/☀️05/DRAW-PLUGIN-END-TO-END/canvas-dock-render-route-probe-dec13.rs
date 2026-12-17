//! 🧭 Incrementally checks one window against the already-derived immutable render view.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DockWindowRoute { pub body: Rect, pub active_matches: bool, pub member: bool, pub active_nonempty: bool }
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DockWindowRouteStep { Blocked, Pending, Complete(Option<DockWindowRoute>) }

enum RoutePhase<'a> {
    Body,
    Active { tabs: &'a [DockStackTab], active: &'a str, body: Rect, byte: usize },
    Tab { tabs: &'a [DockStackTab], body: Rect, active_matches: bool, active_nonempty: bool, index: usize, byte: usize },
    Done(Option<DockWindowRoute>),
}

/// 🧷 Keeps the actual derived view, requested path and window id borrowed until completion.
pub struct DockWindowRouteProbe<'a> {
    body: DockStackBodyProbe<'a>,
    window_id: &'a str,
    phase: RoutePhase<'a>,
}

impl<'a> DockWindowRouteProbe<'a> {
    /// 🌱 Creates an unscanned exact-route probe for one immutable derived view.
    pub fn new(view: &'a DockState, bounds: Rect, path: &'a [usize], window_id: &'a str) -> Self {
        Self { body: DockStackBodyProbe::new(view, bounds, path), window_id, phase: RoutePhase::Body }
    }

    /// 💳 Pays for one geometry turn or one byte and membership inspection.
    pub fn step<E>(&mut self, pay: impl FnOnce() -> Result<bool, E>) -> Result<DockWindowRouteStep, E> {
        if let RoutePhase::Done(result) = self.phase { return Ok(DockWindowRouteStep::Complete(result)); }
        if matches!(self.phase, RoutePhase::Body) {
            return match self.body.step(pay)? {
                DockBodyProbeStep::Blocked => Ok(DockWindowRouteStep::Blocked),
                DockBodyProbeStep::Pending => Ok(DockWindowRouteStep::Pending),
                DockBodyProbeStep::Complete(None) => { self.phase = RoutePhase::Done(None); Ok(DockWindowRouteStep::Complete(None)) },
                DockBodyProbeStep::Complete(Some((tabs, active, body))) => { self.phase = RoutePhase::Active { tabs, active, body, byte: 0 }; Ok(DockWindowRouteStep::Pending) },
            };
        }
        if !pay()? { return Ok(DockWindowRouteStep::Blocked); }
        match &mut self.phase {
            RoutePhase::Active { tabs, active, body, byte } => {
                let a=active.as_bytes();let b=self.window_id.as_bytes();
                if a.len()!=b.len() || (*byte<a.len() && a[*byte]!=b[*byte]) {
                    self.phase=RoutePhase::Tab { tabs, body:*body, active_matches:false, active_nonempty:!a.is_empty(), index:0, byte:0 };
                } else if *byte==a.len() {
                    self.phase=RoutePhase::Tab { tabs, body:*body, active_matches:true, active_nonempty:!a.is_empty(), index:0, byte:0 };
                } else { *byte+=1; }
            }
            RoutePhase::Tab { tabs, body, active_matches, active_nonempty, index, byte } => {
                let Some(tab)=tabs.get(*index) else {
                    let result=Some(DockWindowRoute{body:*body,active_matches:*active_matches,member:false,active_nonempty:*active_nonempty});
                    self.phase=RoutePhase::Done(result);return Ok(DockWindowRouteStep::Complete(result));
                };
                let a=tab.window_id.as_bytes();let b=self.window_id.as_bytes();
                if a.len()!=b.len() || (*byte<a.len() && a[*byte]!=b[*byte]) { *index+=1;*byte=0; }
                else if *byte==a.len() {
                    let result=Some(DockWindowRoute{body:*body,active_matches:*active_matches,member:true,active_nonempty:*active_nonempty});
                    self.phase=RoutePhase::Done(result);return Ok(DockWindowRouteStep::Complete(result));
                } else { *byte+=1; }
            }
            _ => unreachable!(),
        }
        Ok(DockWindowRouteStep::Pending)
    }
}
