//! 💰 full eighteen-table Rewriting owner assembly.
#[path="📤️projection/🦀️.rs"]
mod projection;
#[path="🗂️indexes/🦀️.rs"]
mod indexes;
#[path="🌲️properties/🦀️.rs"]
mod properties;
#[path="📥️reconstruction/🦀️.rs"]
mod reconstruction;
pub(super) use projection::project;
pub(super) use reconstruction::reconstruct;

fn integer(value:&str,control:&mut semio_os_kernel::sqlite_snapshot::SqliteSnapshotControl<'_>,phase:semio_os_kernel::sqlite_snapshot::SqliteSnapshotPhase)->Result<(),semio_framework_value::ValueError>{
 let bytes=value.as_bytes();let digits=if matches!(bytes.first(),Some(b'+'|b'-')){&bytes[1..]}else{bytes};
 if digits.is_empty(){return Err(indexes::invalid("Rewriting integer requires decimal digits"))}
 for (index,chunk) in digits.chunks(65536).enumerate(){if !chunk.iter().all(u8::is_ascii_digit){return Err(indexes::invalid("Rewriting integer requires decimal digits"))}control.checkpoint(phase,((index+1)*65536).min(digits.len()),digits.len())?;}
 Ok(())
}
