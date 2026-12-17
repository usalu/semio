//! 🚦️ The signal guard of the termination crate: the pure decision twin of `🟦️.ts` and the one door that calls `kill(2)`.
//! @see ./🧬️schema/🔣️.json
//! @see ./🧪️tests/🧫️fixtures/🔣️.json

const MINIMUM_PID: i64 = 2;

#[derive(Clone, Copy, Debug)]
pub struct Row { pub pid: i64, pub parent: i64, pub group: i64, pub start: i64, pub uid: i64 }

#[derive(Clone, Copy, Debug)]
pub struct Sender<'a> { pub pid: i64, pub uid: i64, pub ancestors: &'a [i64] }

#[derive(Clone, Copy, Debug)]
pub struct Target { pub pid: i64, pub start: Option<i64>, pub group: bool }

#[derive(Debug, PartialEq, Eq)]
pub struct Plan { pub sent: Vec<i64>, pub refused: Vec<(i64, &'static str)> }

fn maximum(signal: &str) -> Option<usize> {
    match signal { "SIGSTOP" => Some(256), "SIGCONT" | "SIGTERM" | "SIGKILL" | "SIGINT" => Some(1024), _ => None }
}

fn valid(pid: i64) -> bool { pid >= MINIMUM_PID }

fn refuse(target: i64, code: &'static str) -> Plan { Plan { sent: Vec::new(), refused: vec![(target, code)] } }

/// 🧮️ Decides a request against a process table without touching a process.
pub fn plan(signal: &str, root: (i64, i64), targets: &[Target], rows: &[Row], me: &Sender) -> Plan {
    let Some(limit) = maximum(signal) else { return refuse(root.0, "signal-unknown") };
    let undo = signal == "SIGCONT";
    let find = |pid: i64| rows.iter().find(|row| row.pid == pid);
    let ancestry: Vec<i64> = std::iter::once(me.pid).chain(me.ancestors.iter().copied()).collect();
    let shield: Vec<i64> = ancestry.iter().filter_map(|pid| find(*pid).map(|row| row.group)).collect();
    let mut tree: Vec<i64> = Vec::new();
    if !undo {
        if !valid(root.0) { return refuse(root.0, "root-reserved") }
        let Some(live) = find(root.0) else { return refuse(root.0, "root-missing") };
        if root.1 <= 0 || live.start != root.1 { return refuse(root.0, "root-identity") }
        if me.ancestors.contains(&root.0) { return refuse(root.0, "root-ancestor") }
        if live.uid != me.uid { return refuse(root.0, "root-uid") }
        let mut queue = std::collections::VecDeque::from([root.0]);
        while let Some(next) = queue.pop_front() {
            if tree.contains(&next) || !valid(next) { continue }
            tree.push(next);
            queue.extend(rows.iter().filter(|row| row.parent == next).map(|row| row.pid));
        }
    }
    let (mut sent, mut refused, mut reached): (Vec<i64>, Vec<(i64, &'static str)>, Vec<i64>) = (Vec::new(), Vec::new(), Vec::new());
    for target in targets {
        if target.group {
            let name = 0 - target.pid;
            if !valid(target.pid) { refused.push((name, "group-reserved")); continue }
            if shield.contains(&target.pid) { refused.push((name, "group-own")); continue }
            let inside: Vec<&Row> = rows.iter().filter(|row| row.group == target.pid).collect();
            if inside.is_empty() { refused.push((name, "target-missing")); continue }
            if inside.iter().any(|row| row.uid != me.uid || (!undo && !tree.contains(&row.pid)) || ancestry.contains(&row.pid)) { refused.push((name, "group-escapes")); continue }
            if !sent.contains(&name) { sent.push(name); reached.extend(inside.iter().map(|row| row.pid)); }
            continue;
        }
        if !valid(target.pid) { refused.push((target.pid, "pid-reserved")); continue }
        let Some(row) = find(target.pid) else { refused.push((target.pid, "target-missing")); continue };
        if target.start.map_or(undo, |start| row.start != start) { refused.push((target.pid, "identity")); continue }
        if row.uid != me.uid { refused.push((target.pid, "uid")); continue }
        if !undo && target.pid == me.pid { refused.push((target.pid, "self")); continue }
        if !undo && me.ancestors.contains(&target.pid) { refused.push((target.pid, "ancestor")); continue }
        if !undo && !tree.contains(&target.pid) { refused.push((target.pid, "outside-tree")); continue }
        if !sent.contains(&target.pid) { sent.push(target.pid); reached.push(target.pid); }
    }
    reached.sort_unstable();
    reached.dedup();
    if reached.len() > limit { return refuse(root.0, "cap") }
    Plan { sent, refused }
}

#[cfg(unix)]
fn number(signal: &str) -> Option<i32> {
    match (signal, cfg!(target_os = "macos")) {
        ("SIGINT", _) => Some(2), ("SIGKILL", _) => Some(9), ("SIGTERM", _) => Some(15),
        ("SIGSTOP", true) => Some(17), ("SIGSTOP", false) => Some(19),
        ("SIGCONT", true) => Some(19), ("SIGCONT", false) => Some(18),
        _ => None,
    }
}

/// 🧨️ Delivers one signal to a pid, or to the process group `-pgid`, that a caller already chose: refuses the reserved ids, journals every signal except SIGCONT in the kill journal first and answers the refusal code.
#[cfg(unix)]
pub fn deliver(target: i64, signal: &str, reason: &str) -> Result<(), &'static str> {
    unsafe extern "C" { fn kill(process: i32, number: i32) -> i32; }
    let Some(number) = number(signal) else { return Err("signal-unknown") };
    if target.unsigned_abs() < MINIMUM_PID as u64 || i32::try_from(target).is_err() { return Err(if target < 0 { "group-reserved" } else { "pid-reserved" }) }
    if signal != "SIGCONT" { super::kill_record::record_kill(target as i32, signal, reason); }
    if unsafe { kill(target as i32, number) } == 0 || std::io::Error::last_os_error().raw_os_error() == Some(3) { Ok(()) } else { Err("send-failed") }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ME: Sender = Sender { pid: 900, uid: 501, ancestors: &[850, 800, 1] };
    const TABLE: [Row; 13] = [
        Row { pid: 1, parent: 0, group: 1, start: 1000, uid: 0 }, Row { pid: 120, parent: 1, group: 120, start: 1100, uid: 0 },
        Row { pid: 121, parent: 1, group: 121, start: 1101, uid: 0 }, Row { pid: 800, parent: 1, group: 800, start: 2000, uid: 501 },
        Row { pid: 850, parent: 800, group: 850, start: 2100, uid: 501 }, Row { pid: 900, parent: 850, group: 900, start: 2200, uid: 501 },
        Row { pid: 1000, parent: 900, group: 1000, start: 3000, uid: 501 }, Row { pid: 1001, parent: 1000, group: 1000, start: 3001, uid: 501 },
        Row { pid: 1002, parent: 1001, group: 1000, start: 3002, uid: 501 }, Row { pid: 1003, parent: 1000, group: 1003, start: 3003, uid: 0 },
        Row { pid: 1100, parent: 1, group: 1100, start: 4000, uid: 501 }, Row { pid: 1101, parent: 1100, group: 1100, start: 4001, uid: 501 },
        Row { pid: 1200, parent: 800, group: 1200, start: 5000, uid: 501 },
    ];
    const fn one(pid: i64, start: Option<i64>) -> Target { Target { pid, start, group: false } }
    const fn grp(pid: i64) -> Target { Target { pid, start: None, group: true } }

    fn check(name: &str, signal: &str, root: (i64, i64), targets: &[Target], sent: &[i64], refused: &[(i64, &'static str)]) {
        assert_eq!(plan(signal, root, targets, &TABLE, &ME), Plan { sent: sent.to_vec(), refused: refused.to_vec() }, "{name}");
    }

    #[test]
    fn decides_the_fixture_cases() {
        check("owned tree stop", "SIGSTOP", (1000, 3000), &[one(1001, Some(3001)), one(1002, Some(3002))], &[1001, 1002], &[]);
        check("root pid 1 would stop every process", "SIGSTOP", (1, 1000), &[one(120, Some(1100)), one(800, Some(2000))], &[], &[(1, "root-reserved")]);
        check("root pid 0", "SIGSTOP", (0, 0), &[one(1001, Some(3001))], &[], &[(0, "root-reserved")]);
        check("root pid -1", "SIGSTOP", (-1, 0), &[one(1001, Some(3001))], &[], &[(-1, "root-reserved")]);
        check("target pid 1 inside an owned root", "SIGSTOP", (1000, 3000), &[one(1, None)], &[], &[(1, "pid-reserved")]);
        check("target pid 0", "SIGSTOP", (1000, 3000), &[one(0, None)], &[], &[(0, "pid-reserved")]);
        check("target pid -1", "SIGSTOP", (1000, 3000), &[one(-1, None)], &[], &[(-1, "pid-reserved")]);
        check("group 1", "SIGSTOP", (1000, 3000), &[grp(1)], &[], &[(-1, "group-reserved")]);
        check("group 0", "SIGSTOP", (1000, 3000), &[grp(0)], &[], &[(0, "group-reserved")]);
        check("login session group", "SIGSTOP", (1000, 3000), &[grp(800)], &[], &[(-800, "group-own")]);
        check("shell group of the sender", "SIGSTOP", (1000, 3000), &[grp(850)], &[], &[(-850, "group-own")]);
        check("own group", "SIGTERM", (1000, 3000), &[grp(900)], &[], &[(-900, "group-own")]);
        check("owned group", "SIGTERM", (1000, 3000), &[grp(1000)], &[-1000], &[]);
        check("group that holds a stranger", "SIGTERM", (1000, 3000), &[grp(1200)], &[], &[(-1200, "group-escapes")]);
        check("group that holds another user's process", "SIGKILL", (1000, 3000), &[grp(1003)], &[], &[(-1003, "group-escapes")]);
        check("target outside the tree", "SIGSTOP", (1000, 3000), &[one(1200, Some(5000))], &[], &[(1200, "outside-tree")]);
        check("child of another user", "SIGSTOP", (1000, 3000), &[one(1003, Some(3003))], &[], &[(1003, "uid")]);
        check("reused target pid", "SIGSTOP", (1000, 3000), &[one(1001, Some(2999))], &[], &[(1001, "identity")]);
        check("target pinned to an unknown start", "SIGSTOP", (1000, 3000), &[one(1001, Some(0))], &[], &[(1001, "identity")]);
        check("reused root pid", "SIGSTOP", (1000, 2500), &[one(1001, Some(3001))], &[], &[(1000, "root-identity")]);
        check("root without a pinned start", "SIGSTOP", (1000, 0), &[one(1001, Some(3001))], &[], &[(1000, "root-identity")]);
        check("root gone", "SIGSTOP", (1999, 5), &[one(1001, Some(3001))], &[], &[(1999, "root-missing")]);
        check("orphaned holder keeps its own tree", "SIGSTOP", (1100, 4000), &[one(1101, Some(4001))], &[1101], &[]);
        check("orphaned holder reaching its adopter", "SIGSTOP", (1100, 4000), &[one(1, Some(1000)), one(120, Some(1100))], &[], &[(1, "pid-reserved"), (120, "uid")]);
        check("session-wide tree from the login process", "SIGSTOP", (800, 2000), &[one(850, Some(2100)), one(1200, Some(5000))], &[], &[(800, "root-ancestor")]);
        check("tree of the sender's parent", "SIGSTOP", (850, 2100), &[one(900, Some(2200))], &[], &[(850, "root-ancestor")]);
        check("sender is its own root and spares itself", "SIGSTOP", (900, 2200), &[one(900, Some(2200)), one(1000, Some(3000))], &[1000], &[(900, "self")]);
        check("continue after the root died", "SIGCONT", (1999, 0), &[one(1001, Some(3001)), one(1002, Some(3002))], &[1001, 1002], &[]);
        check("continue a reused pid", "SIGCONT", (1000, 3000), &[one(1001, Some(9999))], &[], &[(1001, "identity")]);
        check("continue without a pin", "SIGCONT", (1000, 3000), &[one(1001, None)], &[], &[(1001, "identity")]);
        check("continue pid 1", "SIGCONT", (1000, 3000), &[one(1, Some(1000))], &[], &[(1, "pid-reserved")]);
        check("continue group 1", "SIGCONT", (1000, 3000), &[grp(1)], &[], &[(-1, "group-reserved")]);
        check("unknown signal", "SIGUSR1", (1000, 3000), &[one(1001, Some(3001))], &[], &[(1000, "signal-unknown")]);
        check("kill with root 1", "SIGKILL", (1, 1000), &[one(1001, Some(3001))], &[], &[(1, "root-reserved")]);
    }

    #[test]
    fn refuses_a_pause_of_more_than_the_cap() {
        let name = "pause that would stop more than the cap";
        let mut rows = TABLE.to_vec();
        rows.extend((0..300).map(|index| Row { pid: 2000 + index, parent: 1100, group: 1100, start: 6000, uid: 501 }));
        let mut targets = vec![one(1101, Some(4001))];
        targets.extend((0..300).map(|index| one(2000 + index, Some(6000))));
        assert_eq!(plan("SIGSTOP", (1100, 4000), &targets, &rows, &ME), Plan { sent: vec![], refused: vec![(1100, "cap")] }, "{name}");
    }

    #[cfg(unix)]
    #[test]
    fn refuses_the_reserved_ids_before_any_signal() {
        for target in [0, 1, -1, i64::MAX, i64::MIN] { assert!(deliver(target, "SIGSTOP", "guard test").is_err(), "{target}"); }
    }
}
