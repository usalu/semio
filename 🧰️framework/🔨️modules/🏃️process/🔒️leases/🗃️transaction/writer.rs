//! ✍️ Holds the Original exclusive SQLite transaction for one ordinary resource.

use super::{database_error, database_path, named_identity, LeaseReadTransaction, POLICY, SCHEMA};
use super::LeaseTransactionError::{self, Busy, Cancelled, Invalid, Unavailable};
use rusqlite::{Connection, OpenFlags};
use std::{path::{Path,PathBuf}, time::Duration};

/// 🔑️ Retains the same exclusive transaction as the retained ordinary resource writer.
pub struct LeaseWriteTransaction {
    connection: Connection,
    path: PathBuf,
    identity: (u64,u64),
}

impl LeaseWriteTransaction {
    /// 📥️ Opens or initializes an ordinary resource under the existing shared directory admission.
    pub fn try_acquire(directory:&Path, resource:&str, cancelled:&dyn Fn()->bool) -> Result<Self,LeaseTransactionError> {
        if cancelled() { return Err(Cancelled); }
        let rules = &SCHEMA["definitions"];
        let catalog = &rules["ClaimRetentionPolicy"]["properties"]["resource"]["const"];
        if resource==POLICY.admission || catalog==resource { return Err(Invalid); }
        let admission = LeaseReadTransaction::open(directory, &POLICY.admission, cancelled)?;
        let path = database_path(directory,resource)?;
        match path.symlink_metadata() {
            Ok(_) => (),
            Err(error) if error.kind()==std::io::ErrorKind::NotFound => {
                let mut options = std::fs::OpenOptions::new();
                options.write(true).create_new(true);
                #[cfg(unix)] { use std::os::unix::fs::OpenOptionsExt; options.mode(0o600); }
                match options.open(&path) {
                    Ok(file) => { if !file.metadata().map_err(|_|Unavailable)?.is_file() { return Err(Invalid); } },
                    Err(error) if error.kind()==std::io::ErrorKind::AlreadyExists => return Err(Busy),
                    Err(_) => return Err(Unavailable),
                }
            }
            Err(_) => return Err(Unavailable),
        }
        let identity = named_identity(&path)?;
        let connection = Connection::open_with_flags(&path, OpenFlags::SQLITE_OPEN_READ_WRITE |
            OpenFlags::SQLITE_OPEN_NO_MUTEX | OpenFlags::SQLITE_OPEN_NOFOLLOW).map_err(database_error)?;
        connection.busy_timeout(Duration::ZERO).map_err(database_error)?;
        connection.execute_batch("PRAGMA trusted_schema=OFF").map_err(database_error)?;
        let mode:String = connection.query_row("PRAGMA journal_mode", [], |row| row.get(0)).map_err(database_error)?;
        if mode!="delete" || cancelled() { return Err(if cancelled() { Cancelled } else { Invalid }); }
        connection.execute_batch("BEGIN EXCLUSIVE").map_err(database_error)?;
        if named_identity(&path)?!=identity { return Err(Invalid); }
        let application:i64 = connection.query_row("PRAGMA application_id", [], |row| row.get(0)).map_err(database_error)?;
        if application==0 {
            let objects:i64 = connection.query_row("SELECT count(*) FROM sqlite_schema WHERE name NOT LIKE 'sqlite_%'", [], |row| row.get(0)).map_err(database_error)?;
            if objects!=0 { return Err(Invalid); }
            connection.execute_batch(rules["RetirementPolicy"]["properties"]["tableSql"]["const"].as_str().ok_or(Invalid)?).map_err(database_error)?;
            connection.pragma_update(None,"application_id",POLICY.application).map_err(database_error)?;
            connection.execute("INSERT INTO semio_resource_lease VALUES(1,1,?1)",[resource]).map_err(database_error)?;
            if cancelled() { return Err(Cancelled); }
            connection.execute_batch("COMMIT; BEGIN EXCLUSIVE").map_err(database_error)?;
        } else if application!=POLICY.application {
            return Err(Invalid);
        }
        let (version,name):(i64,String) = connection.query_row(
            "SELECT version, resource FROM semio_resource_lease WHERE id=1", [], |row| Ok((row.get(0)?,row.get(1)?))
        ).map_err(database_error)?;
        let result=Self { connection,path,identity };
        if version!=1 || name!=resource || !result.original() { return Err(Invalid); }
        if cancelled() { return Err(Cancelled); }
        drop(admission);
        Ok(result)
    }

    /// 🧷️ Checks that the exclusive transaction still covers the initial named resource.
    pub fn original(&self) -> bool {
        !self.connection.is_autocommit() && named_identity(&self.path)==Ok(self.identity)
    }
}
