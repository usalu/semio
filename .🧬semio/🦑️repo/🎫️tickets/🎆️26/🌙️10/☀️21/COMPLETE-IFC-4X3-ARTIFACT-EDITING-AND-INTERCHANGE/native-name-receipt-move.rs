extern crate selected_receipt;
use selected_receipt::{transfer, CommittedSelectedReceipt, Host};
fn twice(host: &mut Host, receipt: CommittedSelectedReceipt) {
    let _ = transfer(host, receipt);
    let _ = transfer(host, receipt);
}
fn main() {}
