struct Borrowed<'a>(&'a String);
impl Drop for Borrowed<'_> { fn drop(&mut self) { let _ = self.0; } }
fn refuse<'a>(_: &'a String, _: &mut Option<Borrowed<'a>>) {}
fn main() {
    let source = Some(String::from("loan"));
    let mut output = None;
    refuse(source.as_ref().unwrap(), &mut output);
    assert!(output.is_none());
    let source = source.unwrap();
    println!("{source}");
}
