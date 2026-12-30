extern crate selected_receipt;
use selected_receipt::CommittedSelectedReceipt;
fn forge() -> CommittedSelectedReceipt {
    CommittedSelectedReceipt { inner: Default::default() }
}
fn main() {}
