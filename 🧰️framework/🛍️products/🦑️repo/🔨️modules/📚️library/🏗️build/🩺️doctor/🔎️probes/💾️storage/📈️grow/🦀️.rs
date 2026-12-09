//! 📈️ The doctor's grow pass: the images and directory partitions that are smaller than the declared need of the platform grow in place, each under its exclusive image lease, tried once.
//! @see ../🟦️.ts

use super::{allocated, partition_directory, ports, read_storage, Ctx};
use semio_framework_io_ordered_json::Json as Ordered;
use semio_framework_native_directory_grow as directories;
pub use semio_framework_native_image_grow::Row;
use semio_framework_native_image_grow::{self as grow, Admission, Control, GrowPort, ImageLease, Leased};
use semio_framework_native_image_shard_growth as shards;
use semio_framework_process_lease_transaction::{LeaseTransactionError, LeaseWriteTransaction};
use semio_framework_repo_cache_elastic as elastic;
use semio_framework_repo_doctor::{Json, Q, BUDGET};
use std::{cell::Cell, fs, path::{Path, PathBuf}, time::Duration};

const HDIUTIL: &str = "/usr/bin/hdiutil";
const COMMAND: Duration = Duration::from_secs(120);

fn convert(value: &Json) -> Ordered { Ordered::parse(&value.compact()).unwrap_or(Ordered::Null) }

fn env(name: &str) -> Option<String> { std::env::var(name).ok() }

fn lease_directory(ctx: &Ctx) -> PathBuf { machine_state::path(&ctx.root, [".cache", "b", "l", "m", "data"], &env) }

/// 🔒️ The exclusive lease of one cache image, tried once without waiting so the doctor never queues behind a build and a live reclaim cycle or opener is never raced; a partition without a mounted lease directory has none and the leases image itself needs none.
pub struct DoctorLease { directory: PathBuf }

impl ImageLease for DoctorLease {
    fn try_exclusive(&self, id: &str, directory: &Path) -> Result<Leased, String> {
        if id == "leases" || !self.directory.exists() { return Ok(Leased::Unneeded); }
        match LeaseWriteTransaction::try_acquire(&self.directory, &format!("native-fixed-image:{}", directory.display()), &|| false) {
            Ok(held) => Ok(Leased::Held(Box::new(held))),
            Err(LeaseTransactionError::Busy) => Ok(Leased::Busy),
            Err(error) => Err(format!("The image lease of {id} is not available: {error:?}")),
        }
    }
}

fn leases(ctx: &Ctx) -> DoctorLease { DoctorLease { directory: lease_directory(ctx) } }

fn need_of(row: &Json) -> u64 { row.g("needBytes").g(ports::platform()).on().unwrap_or(0.0) as u64 }

/// 🧭️ The partitions the grow repair touches on a macOS machine: a mounted image of a partition with a declared need whose filesystem plus one unit is below it, or an automatic elastic image whose mounted volume is pressed. Pure and language-agnostic.
pub fn image_plan(storage: &Json, trailer: f64, unit: f64, pressure: &dyn Fn(&str) -> Option<f64>) -> Vec<String> {
    storage.g("partitions").as_array().iter().filter(|row| {
        let (id, bytes) = (row.g("id").s(), row.g("imageBytes").on());
        row.g("image").s() != "damaged" && row.g("state").s() == "mounted" && bytes.is_some_and(|bytes| {
            row.g("needBytes").on().is_some_and(|need| need > 0.0 && bytes - trailer + unit < need)
                || pressure(id).zip(row.g("freeBytes").on()).is_some_and(|(floor, free)| free < floor)
        })
    }).map(|row| row.g("id").s().to_owned()).collect()
}

fn guard_mount(mount: &Path) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::{MetadataExt, PermissionsExt};
        let (Ok(row), Some(parent)) = (fs::symlink_metadata(mount), mount.parent()) else { return };
        if row.is_dir() && fs::symlink_metadata(parent).is_ok_and(|outer| outer.dev() == row.dev()) { let _ = fs::set_permissions(mount, fs::Permissions::from_mode((row.mode() & !0o222) & 0o7777)); }
    }
}

struct Darwin<'a> { ctx: &'a Ctx, image: PathBuf, mount: PathBuf, failed_attach: Cell<bool> }

impl Darwin<'_> {
    fn find(&self, cleanup: bool) -> Result<Option<String>, String> {
        let never = || false;
        let stop = |ctx: &Ctx| (ctx.cancelled)();
        let inventory = if cleanup { self.ctx.images.inventory(&never) } else { self.ctx.images.inventory(&|| stop(self.ctx)) }?;
        Ok(ports::attached(&inventory, &self.image.to_string_lossy()).map(|(_, device)| device))
    }
}

impl GrowPort for Darwin<'_> {
    fn attached_device(&self, cleanup: bool) -> Result<Option<String>, String> {
        let found = self.find(cleanup)?;
        if found.is_some() || !cleanup || !self.failed_attach.replace(false) { return Ok(found); }
        for _ in 0..4 {
            std::thread::sleep(Duration::from_millis(500));
            if let Some(late) = self.find(cleanup)? { return Ok(Some(late)); }
        }
        Ok(None)
    }
    fn detach(&self, device: &str, cleanup: bool) -> Result<(), String> {
        let result = if cleanup {
            self.ctx.images.detach(device, &|| false).or_else(|error| ports::run(HDIUTIL, &["detach", "-force", device], COMMAND, &|| false).map(|_| ()).or(Err(error)))
        } else {
            self.ctx.images.detach(device, &|| (self.ctx.cancelled)())
        };
        guard_mount(&self.mount);
        result
    }
    fn attach(&self, cleanup: bool) -> Result<(), String> {
        let result = if cleanup { self.ctx.images.attach(&self.image.to_string_lossy(), &self.mount.to_string_lossy(), &|| false) } else { self.ctx.images.attach(&self.image.to_string_lossy(), &self.mount.to_string_lossy(), &|| (self.ctx.cancelled)()) };
        if result.is_err() { self.failed_attach.set(true); }
        result
    }
    fn resize(&self, filesystem_bytes: u64) -> Result<(), String> {
        let arguments = grow::resize_arguments(filesystem_bytes, &self.image.to_string_lossy())?;
        let words: Vec<&str> = arguments.iter().map(String::as_str).collect();
        let stop = || (self.ctx.cancelled)();
        grow::retry_busy(|| ports::run(HDIUTIL, &words, COMMAND, &stop).map(|_| ()), |milliseconds| std::thread::sleep(Duration::from_millis(milliseconds)))
    }
    fn backing_bytes(&self) -> u64 { fs::symlink_metadata(&self.image).map_or(0, |row| row.len()) }
    fn mounts_canonically(&self) -> bool { true }
    fn dispose(&self) {}
}

fn rounded(bytes: u64) -> Ordered { Ordered::from((bytes as f64 / grow::unit_bytes() as f64).round() as u64) }

fn grow_image(ctx: &Ctx, lease: &DoctorLease, id: &str, control: &Control<'_>) -> Result<Row, String> {
    let row = BUDGET.g("partitions").g(id);
    let real = fs::canonicalize(partition_directory(&ctx.root, row.g("directory").s())).map_err(|error| error.to_string())?;
    let held = lease.try_exclusive(id, &real)?;
    if matches!(held, Leased::Busy) { return Ok(Row::skipped(id, "held", "held", Ordered::obj().with("image", Ordered::str(id)))); }
    let (image, mount, receipt_path) = (real.join(grow::BACKING), real.join(grow::MOUNT), real.join(grow::receipt_name()));
    let unreadable = || format!("The receipt of {id} is unreadable / Der Beleg von {id} ist nicht lesbar");
    let receipt = fs::read(&receipt_path).ok().filter(|bytes| bytes.len() <= 65536).and_then(|bytes| Ordered::parse(&String::from_utf8_lossy(&bytes))).ok_or_else(unreadable)?;
    let current = receipt.get("filesystemBytes").and_then(Ordered::as_f64).filter(|value| *value >= 0.0).ok_or_else(unreadable)? as u64;
    let unit = grow::unit_bytes();
    let (need, host) = (need_of(row), ports::free_space(&real, &|| (ctx.cancelled)()).map(|space| space.1));
    let capacity = elastic::host_share_capacity(row.g("capacityBytes").n(), row.g("hostSharePercent").on().unwrap_or(0.0), host.unwrap_or(0) as f64, need as f64) as u64;
    let mounted = ports::free_space(&mount, &|| (ctx.cancelled)()).map(|space| space.1 as f64);
    let allocated = fs::symlink_metadata(&image).map_or(0.0, |facts| allocated(&facts) as f64);
    let rule = convert(BUDGET.g("elastic").g(id));
    let grown = elastic::grow_target((!rule.is_null()).then_some(&rule), "darwin", current as f64, mounted, host.unwrap_or(0) as f64, allocated, unit as f64);
    let target = capacity.saturating_sub(unit).max(grown.map_or(0, |bytes| bytes as u64));
    let free = host.unwrap_or(0) / unit;
    let values = Ordered::obj().with("image", Ordered::str(id)).with("from", rounded(current)).with("to", rounded(target)).with("free", Ordered::from(free)).with("needed", Ordered::from((target + grow::initial_bytes()).saturating_sub(current).div_ceil(unit)));
    match grow::admission(current, target, host)? {
        Admission::Already => return Ok(Row::skipped(id, "current", "current", values)),
        Admission::HostShort => return Ok(Row::skipped(id, "unfit", "unfit", values)),
        Admission::Grow => {}
    }
    let port = Darwin { ctx, image, mount, failed_attach: Cell::new(false) };
    grow::grow(&port, control, target, id)?;
    let temporary = receipt_path.with_extension("json.grow");
    fs::write(&temporary, grow::grown_receipt(&receipt, target).compact()).map_err(|error| error.to_string())?;
    #[cfg(unix)] { use std::os::unix::fs::PermissionsExt; let _ = fs::set_permissions(&temporary, fs::Permissions::from_mode(0o600)); }
    fs::rename(&temporary, &receipt_path).map_err(|error| error.to_string())?;
    drop(held);
    Ok(Row::Grown { id: id.to_owned(), added_bytes: target - current })
}

struct Directories<'a> { ctx: &'a Ctx, lease: DoctorLease }

impl directories::World for Directories<'_> {
    fn host_free_bytes(&self, directory: &Path) -> Option<u64> { ports::free_space(directory, &|| (self.ctx.cancelled)()).map(|space| space.1) }
    fn used_bytes(&self, tree: &Path, maximum_physical_bytes: u64, control: &Control<'_>) -> Result<u64, String> { directories::measure_usage(tree, maximum_physical_bytes, control) }
    fn files(&self) -> &dyn directories::Files { &directories::SystemFiles }
    fn lease(&self) -> &dyn ImageLease { &self.lease }
}

fn run_command(ctx: &Ctx, program: &str, args: &[&str]) -> Result<String, String> { ports::run(program, args, COMMAND, &|| (ctx.cancelled)()) }

fn fail(id: &str, error: String, control: &Control<'_>) -> Result<Row, String> { control.check()?; Ok(Row::failed(id, &error, 200)) }

/// 📈️ Grows the images (macOS: the single images, then the shard images of the compiler partition) or, on a host without images, the directory partitions that are smaller than the declared need; a dry run only names them. Progress and cancellation follow the context; a cancelled pass answers `Err("cancelled")`.
pub fn images(ctx: &Ctx, dry: bool) -> Result<Vec<Row>, String> {
    let control = Control { cancelled: &*ctx.cancelled, progress: &*ctx.progress };
    if ports::platform() != "darwin" {
        let platform = ports::platform();
        let parts: Vec<directories::Partition> = BUDGET.g("partitions").entries().iter().map(|(id, row)| directories::Partition { id: id.clone(), directory: partition_directory(&ctx.root, row.g("directory").s()), capacity_bytes: row.g("capacityBytes").n() as u64, host_share_percent: row.g("hostSharePercent").on().unwrap_or(0.0) as u64, need_bytes: row.g("needBytes").g(platform).on().unwrap_or(0.0) as u64 }).collect();
        return directories::grow_directories(&parts, dry, &Directories { ctx, lease: leases(ctx) }, &control);
    }
    let lease = leases(ctx);
    let budget = convert(&BUDGET);
    let pressure = |id: &str| elastic::pressure(&budget, id);
    let plan = image_plan(&read_storage(ctx), grow::trailer_bytes() as f64, grow::unit_bytes() as f64, &pressure);
    let mut rows = Vec::new();
    for id in &plan {
        control.check()?;
        if dry { rows.push(Row::Grown { id: id.clone(), added_bytes: 0 }); continue; }
        match grow_image(ctx, &lease, id, &control) {
            Ok(row) => rows.push(row),
            Err(error) => rows.push(fail(id, error, &control)?),
        }
    }
    let rust = BUDGET.g("partitions").g("rust");
    let home = partition_directory(&ctx.root, rust.g("directory").s());
    if !dry && home.exists() && rust.g("imageShards").g("enabled").as_bool() == Some(true) {
        let directory = fs::canonicalize(&home).map_err(|error| error.to_string());
        let run = |program: &str, args: &[&str]| run_command(ctx, program, args);
        let world = shards::Darwin { run: &run, lease: &lease };
        match directory.and_then(|directory| shards::grow_shards(&directory, &convert(rust.g("imageShards")), "darwin", &world, &control)) {
            Ok(found) => rows.extend(found),
            Err(error) => rows.push(fail("r", error, &control)?),
        }
    }
    Ok(rows)
}

/// 🖨️ The rows of a pass as the stage reads them.
pub fn json(rows: &[Row]) -> Ordered { Ordered::Arr(rows.iter().map(Row::json).collect()) }

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
