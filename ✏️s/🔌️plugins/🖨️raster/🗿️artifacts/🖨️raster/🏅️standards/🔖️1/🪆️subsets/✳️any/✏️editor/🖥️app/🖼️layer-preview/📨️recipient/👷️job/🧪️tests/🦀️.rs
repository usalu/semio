//! 🧪️ The factory input admits only an exact nine-byte job identity.
use super::*;

#[test]
fn exact_input_decoding() {
    assert_eq!(include_str!("cases.tsv").lines().count(), 7);
    let job: u64 = 0x0102_0304_0506_0708;
    let mut input = vec![3];
    input.extend_from_slice(&job.to_le_bytes());
    assert_eq!(decode(job, &input), Some(3));
    assert_eq!(decode(job + 1, &input), None);
    assert_eq!(decode(job, &input[..8]), None);
    input.push(0);
    assert_eq!(decode(job, &input), None);
}
