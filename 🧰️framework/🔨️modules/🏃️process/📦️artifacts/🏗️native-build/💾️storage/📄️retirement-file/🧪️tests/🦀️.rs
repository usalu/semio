use super::*;
use std::cell::{Cell, RefCell};

const CORPUS: &str = include_str!("../🔣️.json");

struct Replay { declared: u64, data: Vec<u8>, reads: Cell<usize>, opened: Cell<usize>, closed: Cell<usize> }

struct Reader<'a> { replay: &'a Replay, at: usize }

impl Drop for Reader<'_> { fn drop(&mut self) { self.replay.closed.set(self.replay.closed.get() + 1); } }

fn file(size: u64) -> Stat { Stat { dev: 1, ino: 2, nlink: 1, size, mtime_ns: 1, ctime_ns: 1, file: true, directory: false, symlink: false } }

impl Handle for Reader<'_> {
    fn stat(&mut self) -> std::io::Result<Stat> { Ok(file(self.replay.declared)) }
    fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
        let count = buffer.len().min(1).min(self.replay.data.len() - self.at);
        buffer[..count].copy_from_slice(&self.replay.data[self.at..self.at + count]);
        self.at += count;
        self.replay.reads.set(self.replay.reads.get() + count);
        Ok(count)
    }
}

impl Fs for Replay {
    fn lstat(&self, path: &Path) -> std::io::Result<Stat> { Ok(if path == Path::new("/record") { file(self.declared) } else { Stat { directory: true, file: false, ..file(0) } }) }
    fn open(&self, _: &Path) -> std::io::Result<Box<dyn Handle + '_>> { self.opened.set(self.opened.get() + 1); Ok(Box::new(Reader { replay: self, at: 0 })) }
}

fn oracle(maximum: f64, declared: u64, actual: &str) -> bool {
    let program = "import sqlite3,sys;m,d,a=float(sys.argv[1]),int(sys.argv[2]),sys.argv[3];db=sqlite3.connect(':memory:');print(db.execute('SELECT (?1 > 0 AND ?1 < 9007199254740991 AND ?1=CAST(?1 AS INTEGER) AND ?2=length(CAST(?3 AS BLOB)) AND ?2<=?1)',(m,d,a)).fetchone()[0])";
    let output = std::process::Command::new("python3").args(["-I", "-c", program, &maximum.to_string(), &declared.to_string(), actual]).output().expect("python3 is required by the independent oracle");
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    String::from_utf8_lossy(&output.stdout).trim() == "1"
}

#[test]
fn reads_stay_finite_when_a_record_grows_after_stat_and_equal_the_sqlite_oracle() {
    let corpus: Value = serde_json::from_str(CORPUS).unwrap();
    for row in corpus["cases"].as_array().unwrap() {
        let (id, maximum, declared, actual) = (row["id"].as_str().unwrap(), row["maximum"].as_f64().unwrap(), row["declared"].as_u64().unwrap(), row["actual"].as_str().unwrap());
        let replay = Replay { declared, data: actual.as_bytes().to_vec(), reads: Cell::new(0), opened: Cell::new(0), closed: Cell::new(0) };
        let result = read(&replay, Path::new("/record"), maximum, &|_| {});
        assert_eq!(result.is_ok(), row["accepted"].as_bool().unwrap(), "{id}");
        if let Ok(record) = result { assert_eq!((record.bytes.as_slice(), record.stamp), (actual.as_bytes(), format!("1:2:1:{declared}:1:1")), "{id}"); }
        assert_eq!(replay.opened.get(), replay.closed.get(), "{id}");
        assert!(replay.reads.get() as f64 <= (pauses().len() as f64 + 1.0) * (maximum + 1.0), "{id}");
        assert_eq!(row["accepted"].as_bool().unwrap(), oracle(maximum, declared, actual), "{id} oracle");
    }
}

#[test]
fn the_pauses_are_the_descriptor_protocol_and_a_record_that_keeps_changing_is_a_concurrent_edit() {
    assert_eq!(pauses(), [10, 40, 160]);
    let replay = Replay { declared: 4, data: b"dat".to_vec(), reads: Cell::new(0), opened: Cell::new(0), closed: Cell::new(0) };
    let slept = RefCell::new(Vec::new());
    assert!(matches!(read(&replay, Path::new("/record"), 4.0, &|span| slept.borrow_mut().push(span.as_millis())), Err(Error::Concurrent(_))));
    assert_eq!(*slept.borrow(), [10, 40, 160]);
}

#[test]
fn a_rescan_adopts_only_identical_bytes_and_refuses_changed_content() {
    let held = Record { bytes: b"data".to_vec(), stamp: "x".to_owned() };
    let same = Replay { declared: 4, data: b"data".to_vec(), reads: Cell::new(0), opened: Cell::new(0), closed: Cell::new(0) };
    let policy = Rescan { rescans: 2, delay: Duration::ZERO };
    assert_eq!(rescan(&same, Path::new("/record"), 4.0, &held, policy, &|_| {}, &mut |_| {}).unwrap().bytes, b"data");
    let other = Replay { data: b"dxta".to_vec(), ..Replay { declared: 4, data: Vec::new(), reads: Cell::new(0), opened: Cell::new(0), closed: Cell::new(0) } };
    assert_eq!(rescan(&other, Path::new("/record"), 4.0, &held, policy, &|_| {}, &mut |_| {}).unwrap_err(), Error::Terminal);
    let unquiet = Replay { declared: 4, data: b"dat".to_vec(), reads: Cell::new(0), opened: Cell::new(0), closed: Cell::new(0) };
    let attempts = Cell::new(0);
    assert_eq!(rescan(&unquiet, Path::new("/record"), 4.0, &held, policy, &|_| {}, &mut |_| attempts.set(attempts.get() + 1)).unwrap_err(), Error::Terminal);
    assert_eq!(attempts.get(), 2);
}

#[cfg(unix)]
#[test]
fn the_real_file_system_reads_a_file_and_refuses_links_and_oversize_records() {
    let root = std::env::temp_dir().join(format!("semio-retirement-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    let root = std::fs::canonicalize(root).unwrap();
    std::fs::write(root.join("record"), "data").unwrap();
    let record = read(&Os, &root.join("record"), 16.0, &|_| {}).unwrap();
    assert_eq!(record.bytes, b"data");
    assert!(matches!(read(&Os, &root.join("record"), 3.0, &|_| {}), Err(Error::Refused(_))));
    std::os::unix::fs::symlink(root.join("record"), root.join("alias")).unwrap();
    assert!(matches!(read(&Os, &root.join("alias"), 16.0, &|_| {}), Err(Error::Refused(_))));
    std::fs::hard_link(root.join("record"), root.join("twin")).unwrap();
    assert!(matches!(read(&Os, &root.join("record"), 16.0, &|_| {}), Err(Error::Refused(_))));
    let _ = std::fs::remove_dir_all(root);
}
