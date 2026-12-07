use super::*;
use std::fs;
use std::path::PathBuf;

struct Acknowledge<'a> {
    path: PathBuf,
    observed: &'a mut Vec<u8>,
    progress: Vec<u8>,
}

impl Write for Acknowledge<'_> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.observed.extend_from_slice(bytes);
        if *self.observed == self.progress {
            fs::write(&self.path, self.observed.as_slice())?;
        }
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> { Ok(()) }
}

#[test]
fn diagnostics_arrive_before_the_child_finishes_and_respect_capture_bounds() {
    let contract: serde_json::Value = serde_json::from_str::<serde_json::Value>(include_str!("../../🧪️tests/🔣️.json")).unwrap()["diagnosticStream"].take();
    let progress = contract["stderr"].as_str().unwrap();
    let output = contract["stdout"].as_str().unwrap();
    let directory = std::env::temp_dir().join(format!("repo-child-diagnostics-{}", std::process::id()));
    fs::create_dir(&directory).unwrap();
    let receipt = directory.join("ack");
    let mut child = Command::new("repo");
    child.args(["--lang=en","tools","exec","--light","python","--","-c", r#"
from pathlib import Path
import os,sys,time
progress,output,excess,ack=sys.argv[1:]
os.write(2,progress.encode())
end=time.monotonic()+10
while not Path(ack).exists() and time.monotonic()<end:
    time.sleep(.01)
if Path(ack).read_bytes()!=progress.encode(): sys.exit(2)
os.write(1,output.encode())
os.write(2,excess.encode())
"#, progress, output, contract["trailingStderr"].as_str().unwrap()]).arg(&receipt);
    let mut mirrored = Vec::new();
    let response = capture_output_with_stderr(child, Duration::from_secs(30), contract["maximumBytes"].as_u64().unwrap() as usize,
        Some(&||false), ||{}, ||Ok(Acknowledge { path: receipt.clone(), observed: &mut mirrored, progress: progress.as_bytes().to_vec() }));
    let observed = fs::read(&receipt);
    fs::remove_dir_all(directory).unwrap();
    let result = response.unwrap();
    assert_eq!(result.exit, Some(0));
    assert_eq!(result.stdout, output.as_bytes());
    assert_eq!(result.stderr, progress.as_bytes());
    assert_eq!(observed.unwrap(), result.stderr);
    assert_eq!(mirrored, result.stderr);
    assert!(result.overflow);
}
