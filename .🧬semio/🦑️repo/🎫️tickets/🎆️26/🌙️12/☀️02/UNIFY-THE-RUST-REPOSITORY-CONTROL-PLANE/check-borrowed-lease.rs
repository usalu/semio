use semio_framework_process_lease_transaction::{LeaseTransactionError, QueueRegistration};
use std::path::Path;

pub fn inspect(reader: &mut QueueRegistration, directory: &Path, resource: &str) -> Result<Option<bool>, LeaseTransactionError> {
    Ok(reader.try_grant(&|| false)?.map(|grant| grant.covers(directory, resource)))
}
