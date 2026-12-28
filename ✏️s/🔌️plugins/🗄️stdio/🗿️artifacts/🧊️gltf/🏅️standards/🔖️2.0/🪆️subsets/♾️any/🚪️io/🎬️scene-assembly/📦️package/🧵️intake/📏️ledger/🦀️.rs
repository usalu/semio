//! 📏️ Fixed-frame package-wide member reservation and verified commit.
use super::{MAX_PACKAGE_BYTES, MAX_RECORDS, PackageIntakeError, PackageTransitionBudget, PackageTransitionProgress};

/// 🧮️ Counts committed direct and archive members together; one provisional extent is admitted at a time.
#[derive(Default, semio_framework_value::RetireOwned)]
pub struct PackageLedger { files: usize, bytes: usize, pending: Option<usize> }
impl PackageLedger {
    /// 📦️ Starts at previously committed, caller-owned members.
    pub fn from_committed(files: usize, bytes: usize) -> Result<Self, PackageIntakeError> {
        if files > MAX_RECORDS { return Err(PackageIntakeError::TooManyFiles); }
        if bytes > MAX_PACKAGE_BYTES { return Err(PackageIntakeError::TooLarge); }
        Ok(Self { files, bytes, pending: None })
    }
    pub fn files(&self) -> usize { self.files }
    pub fn bytes(&self) -> usize { self.bytes }
    pub fn pending(&self) -> Option<usize> { self.pending }
    /// 📐️ Quotes construction and transfer of the fixed archive intake frame.
    pub fn archive_start_demand() -> PackageTransitionBudget {
        PackageTransitionBudget { items: 1, copy_bytes: std::mem::size_of::<super::PackageIntake>() + std::mem::size_of::<semio_framework_deflate::zip_archive::ZipDirectoryCursor>(), work: 1 }
    }
    /// 📦️ Preflights an immutable ZIP against this same committed package envelope.
    pub fn start_archive(&self, source_len: usize, grant: PackageTransitionBudget) -> (PackageTransitionProgress, Result<Option<super::PackageIntake>, PackageIntakeError>) {
        if self.pending.is_some() { return (Default::default(), Err(PackageIntakeError::WrongStage)); }
        let Some(step) = super::PackageIntake::transition(grant, Self::archive_start_demand().copy_bytes) else { return (Default::default(), Ok(None)); };
        (step, super::PackageIntake::new(source_len, self.bytes, self.files).map(Some))
    }
    /// ⛽️ Quotes the fixed effects of one reservation, commit or cancellation turn.
    pub fn transition_demand() -> PackageTransitionBudget { PackageTransitionBudget { items: 1, copy_bytes: std::mem::size_of::<Self>(), work: 1 } }
    fn admit(grant: PackageTransitionBudget) -> Option<PackageTransitionProgress> { super::PackageIntake::transition(grant, std::mem::size_of::<Self>()) }
    /// 🎟️ Reserves one previously admitted path and declared member extent without publishing it.
    pub fn reserve(&mut self, length: usize, grant: PackageTransitionBudget) -> (PackageTransitionProgress, Result<bool, PackageIntakeError>) {
        if self.pending.is_some() { return (Default::default(), Err(PackageIntakeError::WrongStage)); }
        let Some(step) = Self::admit(grant) else { return (Default::default(), Ok(false)); };
        if self.files == MAX_RECORDS { return (step, Err(PackageIntakeError::TooManyFiles)); }
        if length > MAX_PACKAGE_BYTES - self.bytes { return (step, Err(PackageIntakeError::TooLarge)); }
        self.pending = Some(length); (step, Ok(true))
    }
    /// ✅️ Charges an already verified member only when its index and bytes become committed.
    pub fn commit(&mut self, grant: PackageTransitionBudget) -> (PackageTransitionProgress, Result<bool, PackageIntakeError>) {
        let Some(length) = self.pending else { return (Default::default(), Err(PackageIntakeError::WrongStage)); };
        let Some(step) = Self::admit(grant) else { return (Default::default(), Ok(false)); };
        self.files += 1; self.bytes += length; self.pending = None; (step, Ok(true))
    }
    /// 🛑️ Releases a provisional accounting reservation after failure or cancellation.
    pub fn cancel(&mut self, grant: PackageTransitionBudget) -> (PackageTransitionProgress, Result<bool, PackageIntakeError>) {
        if self.pending.is_none() { return (Default::default(), Err(PackageIntakeError::WrongStage)); }
        let Some(step) = Self::admit(grant) else { return (Default::default(), Ok(false)); };
        self.pending = None; (step, Ok(true))
    }
}
