/// 🪪 Names one inactive hit in the current staging registry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StagedHitReservation {
    slot: usize,
    serial: u64,
}

#[derive(Clone, Copy)]
struct ReservedHit {
    index: usize,
    serial: u64,
    rect: Rect,
}

impl<E> HitRegistry<E> {
    fn reserve(&mut self, mut target: HitTarget<E>) -> Result<StagedHitReservation, HitTarget<E>> {
        let index = self.staging.len();
        if index >= HIT_TARGET_CAPACITY || index >= self.staging.capacity() {
            return Err(target);
        }
        let Some(slot) = self.reservations.iter().position(Option::is_none) else {
            return Err(target);
        };
        let Some(serial) = self.next_reservation.checked_add(1) else {
            return Err(target);
        };
        let rect = std::mem::replace(&mut target.rect, Rect::default());
        self.staging.push(target);
        self.reservations[slot] = Some(ReservedHit { index, serial, rect });
        self.next_reservation = serial;
        self.reservation_count += 1;
        Ok(StagedHitReservation { slot, serial })
    }

    fn has_reservations(&self) -> bool {
        self.reservation_count != 0
    }

    fn activate(&mut self, reservations: &[Option<StagedHitReservation>]) -> bool {
        if reservations.len() > self.reservations.len() {
            return false;
        }
        for (index, reservation) in reservations.iter().enumerate().filter_map(|(index, value)| value.map(|value| (index, value))) {
            if reservations[..index].contains(&Some(reservation))
                || !self.reservations.get(reservation.slot).and_then(Option::as_ref)
                    .is_some_and(|entry| entry.serial == reservation.serial && entry.index < self.staging.len())
            {
                return false;
            }
        }
        for reservation in reservations.iter().flatten() {
            let entry = self.reservations[reservation.slot].take().expect("checked staged hit reservation");
            self.staging[entry.index].rect = entry.rect;
            self.reservation_count -= 1;
        }
        true
    }
}
