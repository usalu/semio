
    #[test]
    fn artboard_text_chunk_lookup_is_bounded_across_crlf_and_utf8() {
        use std::cell::Cell;

        struct Measured<'a> {
            chunks: &'a [&'a str],
            reads: Cell<usize>,
        }

        impl Utf8Text for Measured<'_> {
            fn text_bytes(&self) -> usize {
                self.chunks.iter().map(|chunk| chunk.len()).sum()
            }

            fn text_chunk_count(&self) -> usize {
                self.chunks.len()
            }

            fn text_chunk(&self, index: usize) -> Option<&str> {
                self.reads.set(self.reads.get() + 1);
                self.chunks.get(index).copied()
            }
        }

        let first = "a".repeat(62) + "é\r";
        let chunks = [first.as_str(), "\n🙂ç", "", "\rxy"];
        let text = Measured { chunks: &chunks, reads: Cell::new(0) };
        let mut work = ArtboardWork::new();
        assert!(!work.measure_text_turn(&text));
        assert_eq!((work.chunk, work.offset, work.current, text.reads.get()), (0, 64, 63, 1));
        assert!(work.measure_text_turn(&text));
        assert_eq!((work.lines, work.columns, work.current, text.reads.get()), (3, 63, 2, 5));
    }
