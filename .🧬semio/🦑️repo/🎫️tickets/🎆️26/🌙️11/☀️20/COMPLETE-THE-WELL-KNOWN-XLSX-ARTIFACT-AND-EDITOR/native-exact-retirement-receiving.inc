
impl StepContext<'_> {
 /// 🛟️ Restores a typed original retirement action only with its complete frozen quote.
 pub fn with_native_retirement_receiving_exact_value<T>(
  &mut self, out: &mut Option<Outcome<T>>, quote: (G, u64),
  operation: impl FnOnce(&mut Recovery<'_, '_>, G, u64) -> Result<T, ValueError>,
 ) -> Result<bool, Failure> {
  if !self.original_retirement_active() {
   return Err(ValueError::invariant("exact native recovery requires an original retirement turn").into());
  }
  let mut operation = Some(operation);
  self.original_receiving_outcome_exact(
   out, Some(quote), Self::quote_floor(quote.0),
   Operation::RecoverValue(&mut |native, grant, units| {
    operation.take().ok_or_else(|| ValueError::invariant("exact native recovery ran twice"))?(native, grant, units)
   }), true, None, None,
  )
 }
}
