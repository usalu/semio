//! 🫴️ Picked files a host keeps for one follow-up request, by reference: a command that declares the `heldFile` argument is told a number for the file a person picked or dropped, and asks for it by that number instead of carrying the content through arguments, state or history.

/// 🎟️ The argument that names a held file.
pub const HELD_FILE_ARG: &str = "heldFile";
/// ⏱️ How long a host keeps a file nobody asks for.
pub const HELD_FILE_MILLISECONDS: u64 = 600_000;

/// 🗄️ The files a host holds, one per owner; twin of `🟦️.ts` in the React shell.
pub struct HeldFiles<T> {
    last: u32,
    held: Vec<(u32, String, u64, T)>,
}

impl<T> Default for HeldFiles<T> {
    fn default() -> Self {
        Self { last: 0, held: Vec::new() }
    }
}

impl<T> HeldFiles<T> {
    /// 🫴️ Keeps `file` for `owner` in place of what it held before; the number to ask for it by.
    pub fn hold(&mut self, owner: &str, file: T, now: u64) -> u32 {
        self.expire(now);
        self.close(owner);
        self.last = self.last.wrapping_add(1).max(1);
        self.held.push((self.last, owner.to_string(), now, file));
        self.last
    }
    /// 📤️ Hands the file over and forgets it.
    pub fn take(&mut self, token: u32, now: u64) -> Option<T> {
        self.expire(now);
        let at = self.held.iter().position(|entry| entry.0 == token)?;
        Some(self.held.remove(at).3)
    }
    /// ✖️ Forgets the file of a dismissed question.
    pub fn release(&mut self, token: u32) {
        self.held.retain(|entry| entry.0 != token);
    }
    /// 🚪️ Forgets what a closed owner held.
    pub fn close(&mut self, owner: &str) {
        self.held.retain(|entry| entry.1 != owner);
    }
    /// ⌛️ Forgets what has been held too long.
    pub fn expire(&mut self, now: u64) {
        self.held.retain(|entry| now.saturating_sub(entry.2) < HELD_FILE_MILLISECONDS);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn held_files_follow_the_shared_cases() {
        let law: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/🫴️held-files/🔣️.json")).expect("held-files fixture");
        assert_eq!(law["milliseconds"].as_u64(), Some(HELD_FILE_MILLISECONDS));
        for case in law["cases"].as_array().unwrap() {
            let mut held = HeldFiles::<String>::default();
            for step in case["steps"].as_array().unwrap() {
                let number = |at: usize| step[at].as_u64().unwrap();
                match step[0].as_str().unwrap() {
                    "hold" => assert_eq!(u64::from(held.hold(step[1].as_str().unwrap(), step[2].as_str().unwrap().to_string(), number(3))), number(4), "{}", case["id"]),
                    "take" => assert_eq!(held.take(number(1) as u32, number(2)).as_deref(), step[3].as_str(), "{}", case["id"]),
                    "release" => held.release(number(1) as u32),
                    "close" => held.close(step[1].as_str().unwrap()),
                    other => panic!("unknown step {other}"),
                }
            }
        }
    }
}
