//! 🧰 Ticket-only ownership-law kernel; it is not the framework original grant or retirement implementation.

#[derive(Debug)]
pub struct Pair<T, D> { pub tree: T, pub donor: D }

#[derive(Debug, Default, PartialEq, Eq)]
pub struct AbstractGrant { pub available: usize, pub spent: usize }

/// 🪙 Moves the original pair once after all abstract admission preconditions hold.
pub fn transfer<T, D>(source: &mut Option<Pair<T, D>>, target: &mut Option<Pair<T, D>>, grant: &mut AbstractGrant, required: usize) -> bool {
    if source.is_none() || target.is_some() || grant.available < required { return false; }
    let Some(spent) = grant.spent.checked_add(required) else { return false };
    grant.available -= required;
    grant.spent = spent;
    *target = source.take();
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn insufficient_grant_preserves_both_original_owners() {
        let mut source = Some(Pair { tree: Box::new(1), donor: Box::new(2) });
        let before = (&*source.as_ref().unwrap().tree as *const i32, &*source.as_ref().unwrap().donor as *const i32);
        let mut target = None; let mut grant = AbstractGrant { available: 7, spent: 0 };
        assert!(!transfer(&mut source, &mut target, &mut grant, 8));
        assert_eq!(before, (&*source.as_ref().unwrap().tree as *const i32, &*source.as_ref().unwrap().donor as *const i32));
        assert!(target.is_none()); assert_eq!(grant, AbstractGrant { available: 7, spent: 0 });
    }
    #[test]
    fn success_moves_both_original_owners_once() {
        let mut source = Some(Pair { tree: Box::new(1), donor: Box::new(2) });
        let before = (&*source.as_ref().unwrap().tree as *const i32, &*source.as_ref().unwrap().donor as *const i32);
        let mut target = None; let mut grant = AbstractGrant { available: 8, spent: 0 };
        assert!(transfer(&mut source, &mut target, &mut grant, 8));
        assert_eq!(before, (&*target.as_ref().unwrap().tree as *const i32, &*target.as_ref().unwrap().donor as *const i32));
        assert!(source.is_none()); assert_eq!(grant, AbstractGrant { available: 0, spent: 8 });
        assert!(!transfer(&mut source, &mut target, &mut grant, 8));
    }
    #[test]
    fn occupied_target_and_accounting_overflow_preserve_source() {
        let mut source = Some(Pair { tree: 1, donor: 2 }); let mut target = Some(Pair { tree: 3, donor: 4 });
        let mut grant = AbstractGrant { available: 8, spent: 0 };
        assert!(!transfer(&mut source, &mut target, &mut grant, 8));
        assert_eq!(source.as_ref().unwrap().tree, 1); assert_eq!(target.as_ref().unwrap().tree, 3);
        target = None; grant.spent = usize::MAX;
        assert!(!transfer(&mut source, &mut target, &mut grant, 8));
        assert_eq!(source.as_ref().unwrap().donor, 2); assert!(target.is_none());
        assert_eq!(grant, AbstractGrant { available: 8, spent: usize::MAX });
    }
}
