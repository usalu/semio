use semio_framework_process_lease_transaction::{LeaseTransactionError, QueueRegistration};
use std::path::Path;

pub fn close_too_early(mut reader: QueueRegistration, directory: &Path) -> Result<bool, LeaseTransactionError> {
    let grant = reader.try_grant(&|| false)?.unwrap();
    reader.close()?;
    Ok(grant.covers(directory, "graph"))
}
