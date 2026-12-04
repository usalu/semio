//! 🧷️ Publishes a finite file inside its authorized physical directory.

use super::{bounded, error, io, native, validate_relative, EntryFacts, Error, ErrorKind, Workspace};
use std::io::Write;

/// 🚦️ Reports whether a failure happened before or after the one atomic replacement.
#[derive(Debug)]
pub struct OwnedFileError { pub error:Error, pub committed:bool }

impl From<Error> for OwnedFileError {
    fn from(error:Error) -> Self { Self { error,committed:false } }
}

impl Workspace {
    /// 📂️ Materializes a directory through the anchored workspace descriptor.
    pub fn ensure_owned_directory(&self,path:&str) -> Result<(),Error> {
        validate_relative(path)?;
        bounded(&self.root.join(path))?;
        match native::create_artifact_directory(&self.root,&self.anchor,path) {
            Ok(()) => self.anchor.sync_all().map_err(|failure|io(path,failure))?,
            Err(failure) if failure.kind()==std::io::ErrorKind::AlreadyExists => (),
            Err(failure) => return Err(io(path,failure)),
        }
        if self.entry_facts(path,&||false)?.is_some_and(|entry|entry.directory) { Ok(()) }
        else { Err(error(ErrorKind::Boundary,path,"Physical owned directory required")) }
    }

    /// 📥️ Writes, syncs and atomically replaces a single name after its final admission recheck.
    pub fn publish_owned_file(&self,name:&str,temporary:&str,data:&[u8],expected:Option<&EntryFacts>,
        cancelled:&dyn Fn()->bool, admissible:&dyn Fn()->Result<(),Error>) -> Result<EntryFacts,OwnedFileError> {
        for leaf in [name,temporary] {
            validate_relative(leaf)?;
            bounded(&self.root.join(leaf))?;
            if leaf.contains('/') || name==temporary { return Err(error(ErrorKind::InvalidPath,leaf,"Distinct owned file names required").into()); }
        }
        let check=||if cancelled(){Err(error(ErrorKind::Cancelled,name,"Owned publication cancelled"))}else{Ok(())};
        check()?;
        admissible()?;
        let mut file=native::create_artifact(&self.root,&self.anchor,temporary).map_err(|failure|io(temporary,failure))?;
        let original=EntryFacts::from_handle(&file,temporary)?;
        let staged=(||{
            for block in data.chunks(64*1024) { check()?; file.write_all(block).map_err(|failure|io(temporary,failure))?; }
            file.sync_all().map_err(|failure|io(temporary,failure))?;
            admissible()?;
            let facts=EntryFacts::from_handle(&file,temporary)?;
            if facts.link_count()!=1 || facts.physical_identity()!=original.physical_identity() ||
                self.entry_facts(temporary,&||false)?.as_ref()!=Some(&facts) || self.entry_facts(name,&||false)?.as_ref()!=expected {
                return Err(error(ErrorKind::Conflict,name,"Owned file changed during publication"));
            }
            check()?;
            native::replace_owned(&self.anchor,temporary,name).map_err(|failure|io(name,failure))?;
            Ok(facts)
        })();
        if staged.is_err() && self.entry_facts(temporary,&||false).ok().flatten().is_some_and(|facts|facts.physical_identity()==original.physical_identity()) {
            let _=native::remove_in(&self.root,&self.anchor,temporary);
        }
        let facts=staged?;
        self.anchor.sync_all().map_err(|failure|OwnedFileError {error:io(name,failure),committed:true})?;
        Ok(facts)
    }
}

#[cfg(test)]
mod tests;
