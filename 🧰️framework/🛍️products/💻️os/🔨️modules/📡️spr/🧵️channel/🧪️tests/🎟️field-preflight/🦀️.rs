use semio_os_channel::testkit::codec::{command_field_fits, CommandPageWriter};
use protocol::wire::command_ingress::{COMMAND_MAXIMUM_PAGES, COMMAND_PAGE_MAXIMUM_BYTES};
    use std::sync::atomic::{AtomicUsize, Ordering};

    struct CountingSource { length: usize, reads: AtomicUsize }
    impl semio_framework_value::ByteReadSource for CountingSource {
        fn byte_len(&self) -> usize { self.length }
        fn byte_at(&self, _: usize) -> Option<u8> { self.reads.fetch_add(1, Ordering::Relaxed); Some(0) }
    }

    #[test]
    fn command_field_preflight_preserves_neutral_boundaries() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🗜️codec/🧩️wire-combinators-and-writers/🧪️field-preflight.json")).unwrap();
        assert_eq!(fixture["maximum"].as_u64().unwrap() as usize, COMMAND_MAXIMUM_PAGES * COMMAND_PAGE_MAXIMUM_BYTES);
        for row in fixture["cases"].as_array().unwrap() {
            let written = row["written"].as_u64().unwrap() as usize;
            let length = row["length"].as_u64().unwrap() as usize;
            assert_eq!(command_field_fits(written, length), row["fits"].as_bool().unwrap(), "{row}");
        }
        assert!(!command_field_fits(usize::MAX, usize::MAX));
    }

    #[test]
    fn admitted_command_field_keeps_its_neutral_wire_bytes() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🗜️codec/🧩️wire-combinators-and-writers/🧪️field-preflight.json")).unwrap();
        let wire = &fixture["wire"];
        let bytes = |name: &str| wire[name].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u8).collect::<Vec<_>>();
        let mut writer = CommandPageWriter::try_new().unwrap();
        writer.write(&bytes("prefix")).unwrap();
        writer.bytes(&bytes("bytes")).unwrap();
        let command = writer.finish().unwrap();
        assert_eq!(command.front_page().unwrap().as_slice(), bytes("encoded").as_slice());
    }

    #[test]
    fn impossible_command_field_is_refused_before_any_source_read() {
        let source = CountingSource { length: COMMAND_MAXIMUM_PAGES * COMMAND_PAGE_MAXIMUM_BYTES, reads: AtomicUsize::new(0) };
        let mut writer = CommandPageWriter::try_new().unwrap();
        let fault = writer.bytes(&source).unwrap_err();
        assert_eq!(fault.code.0, "plugin.command-page-count");
        assert_eq!(source.reads.load(Ordering::Relaxed), 0);
        assert_eq!(writer.bytes_written(), 0);
    }
