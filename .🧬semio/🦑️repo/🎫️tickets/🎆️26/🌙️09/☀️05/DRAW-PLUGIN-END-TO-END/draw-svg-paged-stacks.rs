/// 📚️ Index frames grown in separately admitted pages.
#[derive(semio_framework_value::RetireOwned,Default)]
pub struct DrawPagedIndex(pub semio_framework_value::PagedList<IndexWork,{usize::MAX}>);
/// 📚️ Drawing frames grown in separately admitted pages.
#[derive(semio_framework_value::RetireOwned,Default)]
pub struct DrawPagedWork(pub semio_framework_value::PagedList<Work,{usize::MAX}>);
