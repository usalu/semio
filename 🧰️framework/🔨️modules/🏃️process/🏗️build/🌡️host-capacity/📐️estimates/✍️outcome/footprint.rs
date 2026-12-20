//! 👁️ Samples pressure-accounted memory only from the owned process tree.
use std::collections::{BTreeMap,BTreeSet};
use std::time::{Duration,Instant};

const MAX_PROCESSES:usize=16_384;
const MIB:u64=1024*1024;

/// 🧮 Measures the union of owned process trees in MiB, counting a shared descendant once, within `deadline_milliseconds` (the `footprintDeadlineMilliseconds` of the capacity schema).
pub fn trees(roots: &[u32], deadline_milliseconds: u64, cancelled: &dyn Fn() -> bool) -> Option<u64> {
    if roots.is_empty() || roots.contains(&0) || roots.len() > MAX_PROCESSES { return None; }
    let deadline = Instant::now().checked_add(Duration::from_millis(deadline_milliseconds))?;
    let stopped = || cancelled() || Instant::now() >= deadline;
    if stopped() { return None; }
    #[cfg(windows)]
    let observation = platform::SnapshotMemory::begin();
    #[cfg(any(target_os="macos",target_os="linux"))]
    let observation = unix_snapshot::Snapshot::new(
        |pid| semio_framework_process_identity::observe_process_link(u64::from(pid)),
        platform::footprint,
    );
    #[cfg(not(any(windows,target_os="macos",target_os="linux")))]
    let observation = platform::footprint;
    let children = platform::children(roots, &stopped)?;
    union_bytes(roots, &children, observation, &stopped).map(|bytes| bytes.div_ceil(MIB))
}

trait ProcessMemory {
    fn bytes(&mut self, pid: u32) -> Option<u64>;
    fn follows(&mut self, _parent: u32, _child: u32) -> Option<bool> { Some(true) }
    fn stable(&self, _stopped: &dyn Fn() -> bool) -> bool { true }
}

impl<F: FnMut(u32) -> Option<u64>> ProcessMemory for F {
    fn bytes(&mut self, pid: u32) -> Option<u64> { self(pid) }
}

#[cfg(any(windows, test))]
fn creator_edge(parent: u64, child: u64, snapshot: u64) -> Option<bool> {
    if parent > snapshot || child > snapshot || parent == child { return None; }
    Some(parent < child)
}

fn union_bytes(roots: &[u32], children: &Children, mut memory: impl ProcessMemory, stopped: &dyn Fn() -> bool) -> Option<u64> {
    let mut work = roots.to_vec();
    let mut seen = BTreeSet::new();
    let mut total = 0u64;
    while let Some(pid) = work.pop() {
        if stopped() { return None; }
        if !seen.insert(pid) { continue; }
        if seen.len() > MAX_PROCESSES { return None; }
        total = total.checked_add(memory.bytes(pid)?)?;
        if let Some(descendants) = children.get(&pid) {
            for &child in descendants {
                if !seen.contains(&child) && memory.follows(pid, child)? { work.push(child); }
            }
        }
    }
    (seen.len() > 1 && memory.stable(stopped) && !stopped()).then_some(total)
}

type Children=BTreeMap<u32,Vec<u32>>;

#[cfg(any(target_os="macos",target_os="linux"))]
#[path = "🔖️footprint-birth/🦀️.rs"]
mod unix_snapshot;

#[cfg(target_os="macos")]
mod platform {
    use super::*;
    #[repr(C)]
    struct Footprint { uuid:[u8;16], head:[u64;7], bytes:u64, tail:[u64;10] }
    unsafe extern "C" {
        fn proc_listchildpids(pid:i32,buffer:*mut u32,bytes:i32)->i32;
        fn proc_pid_rusage(pid:i32,flavor:i32,buffer:*mut Footprint)->i32;
    }
    pub(super) fn children(roots:&[u32],stopped:&dyn Fn()->bool)->Option<Children>{
        let mut children=Children::new();
        let mut work=roots.to_vec();
        let mut buffer=vec![0u32;MAX_PROCESSES];
        while let Some(pid)=work.pop(){
            if stopped()||children.len()>=MAX_PROCESSES{return None;}
            if children.contains_key(&pid){continue;}
            let used=unsafe{proc_listchildpids(pid.try_into().ok()?,buffer.as_mut_ptr(),(MAX_PROCESSES*4) as i32)};
            let count=usize::try_from(used).ok()?;
            if count>=MAX_PROCESSES {return None;}
            let rows:Vec<_>=buffer[..count].iter().copied().filter(|pid|*pid>0).collect();
            work.extend(&rows);
            children.insert(pid,rows);
        }
        Some(children)
    }

    pub(super) fn footprint(pid:u32)->Option<u64>{
        let mut row=std::mem::MaybeUninit::<Footprint>::zeroed();
        let result=unsafe{proc_pid_rusage(pid.try_into().ok()?,2,row.as_mut_ptr())};
        (result==0).then(||unsafe{row.assume_init()}.bytes)
    }
}

#[cfg(target_os="linux")]
mod platform {
    use super::*;
    use std::{fs,io::Read};
    pub(super) fn children(_roots:&[u32],stopped:&dyn Fn()->bool)->Option<Children>{
        let mut children=Children::new();
        for (index,entry) in fs::read_dir("/proc").ok()?.enumerate(){
            if stopped()||index>=MAX_PROCESSES{return None;}
            let Some(pid)=entry.ok()?.file_name().to_str().and_then(|name|name.parse::<u32>().ok()) else {continue;};
            let Ok(stat)=fs::read_to_string(format!("/proc/{pid}/stat")) else {continue;};
            let (_,rest)=stat.rsplit_once(')')?;
            let mut fields=rest.split_ascii_whitespace();
            if fields.next()?=="Z"{continue;}
            let parent=fields.next()?.parse().ok()?;
            children.entry(parent).or_default().push(pid);
        }
        Some(children)
    }

    pub(super) fn footprint(pid:u32)->Option<u64>{
        let mut text=String::new();
        fs::File::open(format!("/proc/{pid}/smaps_rollup")).ok()?.take(4096).read_to_string(&mut text).ok()?;
        let amount=|key|text.lines().find_map(|line|line.strip_prefix(key)).and_then(|value|value.split_ascii_whitespace().next()?.parse::<u64>().ok());
        amount("Pss:")?.checked_add(amount("SwapPss:")?)?.checked_mul(1024)
    }
}

#[cfg(windows)]
mod platform {
    use super::*;
    type Handle=*mut std::ffi::c_void;
    #[repr(C)]
    struct Process {
        size:u32, usage:u32, pid:u32, heap:usize, module:u32, threads:u32,
        parent:u32, priority:i32, flags:u32, executable:[u16;260],
    }
    #[repr(C)]
    struct Memory { size:u32, faults:u32, other:[usize;8], private_bytes:usize }
    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    struct FileTime { low: u32, high: u32 }
    impl FileTime {
        fn ticks(self) -> u64 { u64::from(self.high) << 32 | u64::from(self.low) }
    }
    #[link(name="kernel32")]
    unsafe extern "system" {
        fn CreateToolhelp32Snapshot(flags:u32,pid:u32)->Handle;
        fn Process32FirstW(snapshot:Handle,row:*mut Process)->i32;
        fn Process32NextW(snapshot:Handle,row:*mut Process)->i32;
        fn OpenProcess(access:u32,inherit:i32,pid:u32)->Handle;
        fn K32GetProcessMemoryInfo(process:Handle,row:*mut Memory,bytes:u32)->i32;
        fn GetSystemTimePreciseAsFileTime(now: *mut FileTime);
        fn GetProcessTimes(process: Handle, creation: *mut FileTime, exit: *mut FileTime,
            kernel: *mut FileTime, user: *mut FileTime) -> i32;
        fn CloseHandle(handle:Handle)->i32;
    }
    struct Owned(Handle);
    impl Drop for Owned { fn drop(&mut self){unsafe{CloseHandle(self.0);}} }
    pub(super) fn children(_roots:&[u32],stopped:&dyn Fn()->bool)->Option<Children>{
        let handle=unsafe{CreateToolhelp32Snapshot(2,0)};
        if handle as isize == -1{return None;}
        let snapshot=Owned(handle);
        let mut row:Process=unsafe{std::mem::zeroed()};
        row.size=std::mem::size_of::<Process>() as u32;
        let mut children=Children::new();
        let mut has_row=unsafe{Process32FirstW(snapshot.0,&mut row)}!=0;
        for _ in 0..MAX_PROCESSES{
            if stopped(){return None;}
            if !has_row {return Some(children);}
            if row.pid!=0{children.entry(row.parent).or_default().push(row.pid);}
            has_row=unsafe{Process32NextW(snapshot.0,&mut row)}!=0;
        }
        None
    }

    pub(super) struct SnapshotMemory {
        at: u64,
        readings: BTreeMap<u32, (u64, u64)>,
    }

    impl SnapshotMemory {
        pub(super) fn begin() -> Self {
            let mut now = FileTime::default();
            unsafe { GetSystemTimePreciseAsFileTime(&mut now) };
            Self { at: now.ticks(), readings: BTreeMap::new() }
        }

        fn read(&mut self, pid: u32) -> Option<(u64, u64)> {
            if let Some(reading) = self.readings.get(&pid) { return Some(*reading); }
            if self.readings.len() >= MAX_PROCESSES { return None; }
            let handle = unsafe { OpenProcess(0x1000, 0, pid) };
            if handle.is_null() { return None; }
            let process = Owned(handle);
            let [mut birth, mut exit, mut kernel, mut user] = [FileTime::default(); 4];
            if unsafe { GetProcessTimes(process.0, &mut birth, &mut exit, &mut kernel, &mut user) } == 0 { return None; }
            let birth = birth.ticks();
            if birth == 0 || birth > self.at || exit.ticks() != 0 { return None; }
            let mut memory: Memory = unsafe { std::mem::zeroed() };
            memory.size = std::mem::size_of::<Memory>() as u32;
            if unsafe { K32GetProcessMemoryInfo(process.0, &mut memory, memory.size) } == 0 { return None; }
            let reading = (birth, memory.private_bytes as u64);
            self.readings.insert(pid, reading);
            Some(reading)
        }
    }

    impl ProcessMemory for SnapshotMemory {
        fn bytes(&mut self, pid: u32) -> Option<u64> { Some(self.read(pid)?.1) }
        fn follows(&mut self, parent: u32, child: u32) -> Option<bool> {
            creator_edge(self.read(parent)?.0, self.read(child)?.0, self.at)
        }
    }
}

#[cfg(not(any(windows,target_os="macos",target_os="linux")))]
mod platform {
    use super::*;
    pub(super) fn children(_roots:&[u32],_stopped:&dyn Fn()->bool)->Option<Children>{None}
    pub(super) fn footprint(_pid:u32)->Option<u64>{None}
}

#[cfg(all(test,any(target_os="linux",target_os="macos",windows)))]
mod tests {
    use super::*;
    use std::{io::{BufRead, Read, Write},process::{Command,Stdio}};
    #[test]
    fn creator_birth_must_precede_the_child_in_the_snapshot() {
        let cases: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/creator-birth.json")).unwrap();
        for case in cases.as_array().unwrap() {
            assert_eq!(creator_edge(case["parent"].as_u64().unwrap(), case["child"].as_u64().unwrap(),
                case["snapshot"].as_u64().unwrap()), case["edge"].as_bool());
        }
    }

    #[test]
    fn combines_only_reachable_process_footprints() {
        let vectors: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/footprint-union.json")).unwrap();
        for case in vectors["cases"].as_array().unwrap() {
            let mut children = Children::new();
            let mut sizes = BTreeMap::new();
            for process in case["processes"].as_array().unwrap() {
                let pid = process["pid"].as_u64().unwrap() as u32;
                sizes.insert(pid, process["bytes"].as_u64());
                if let Some(parent) = process["parent"].as_u64() {
                    children.entry(parent as u32).or_default().push(pid);
                }
            }
            let roots = case["roots"].as_array().unwrap().iter().map(|pid| pid.as_u64().unwrap() as u32).collect::<Vec<_>>();
            let mut reads = BTreeSet::new();
            let total = union_bytes(&roots, &children, |pid| {
                assert!(reads.insert(pid));
                sizes.get(&pid).copied().flatten()
            }, &|| case["cancelled"] == true);
            assert_eq!(total, case["expectedBytes"].as_u64(), "{}", case["id"]);
        }
    }

    #[cfg(any(target_os="macos",target_os="linux"))]
    #[test]
    fn checks_births_and_parent_links_through_the_memory_sample() {
        use std::cell::RefCell;
        use semio_framework_process_identity::Birth;
        let cases: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/tree-link.json")).unwrap();
        let children = BTreeMap::from([(10,vec![11]),(11,vec![12])]);
        for case in cases.as_array().unwrap() {
            let reads = RefCell::new(BTreeSet::new());
            let observe = |pid| {
                let key = if reads.borrow_mut().insert(pid) { "before" } else { "after" };
                let record = case[key].as_array()?.iter().find(|row| row[0].as_u64() == Some(u64::from(pid)))?;
                Some(Birth { parent: record[1].as_u64()?, start_ms: record[2].as_u64()? })
            };
            let bytes = |pid| case["bytes"][usize::try_from(pid - 10).ok()?].as_u64();
            let measured = union_bytes(&[10], &children, unix_snapshot::Snapshot::new(observe, bytes), &|| false);
            assert_eq!(measured, case["expected"].as_u64(), "{}", case["id"]);
        }
    }

    #[test]
    fn reads_charged_memory_of_a_live_tree() {
        const CHILD:&str="SEMIO_ESTIMATE_FOOTPRINT_CHILD";
        if std::env::var_os(CHILD).is_some(){
            let mut storage=vec![0u8;32*1024*1024];
            for index in (0..storage.len()).step_by(4096){storage[index]=7;}
            println!("\nfootprint-ready");
            std::io::stdout().flush().unwrap();
            std::io::stdin().read_to_end(&mut Vec::new()).unwrap();
            std::hint::black_box(storage);
            return;
        }
        let spawn_leaf = || Command::new(std::env::current_exe().unwrap())
            .args(["--exact","outcome::footprint::tests::reads_charged_memory_of_a_live_tree","--nocapture"])
            .env(CHILD,"1").stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
        let mut leaves = [spawn_leaf(), spawn_leaf()];
        let ready = leaves.iter_mut().all(|leaf| {
            std::io::BufReader::new(leaf.stdout.as_mut().unwrap()).lines().map_while(Result::ok).any(|line| line == "footprint-ready")
        });
        let owner = ready.then(|| trees(&[std::process::id()], 600, &|| false)).flatten();
        let siblings = ready.then(|| trees(&[leaves[0].id(), leaves[1].id()], 600, &|| false)).flatten();
        for mut leaf in leaves { drop(leaf.stdin.take()); assert!(leaf.wait().unwrap().success()); }
        assert!(owner.is_some_and(|mb| mb >= 64), "ready={ready}, owner={owner:?}, siblings={siblings:?}");
        assert!(siblings.is_some_and(|mb| mb >= 64), "{siblings:?}");
    }
}