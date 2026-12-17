# Proposed Unsupported Disposition

The schema and socket test hunks below are a design input only; the installed native scheduler still uses the existing wire digest. No disposition currently says that cached replay is unsupported without asserting an admission or unrelated resource refusal.

```json
    "UnsupportedV1": {
      "type": "object",
      "additionalProperties": false,
      "required": ["v", "op", "operation"],
      "properties": {
        "v": {"const": 1},
        "op": {"const": "unsupported"},
        "operation": {"const": "cached"}
      }
    },
```

```rust
    #[test]
    fn cached_replay_is_explicitly_unsupported_without_changing_admission() {
        let fixture: Value = serde_json::from_str(include_str!("cached-unsupported.json")).unwrap();
        let directory = scratch("cached-unsupported");
        let endpoint = directory.join("b.sock");
        let broker = broker::Broker::start(broker::Config { endpoint: endpoint.clone(), physical_bytes: 2 << 30, parent_allowance_bytes: None, store: directory, profile: "dev".into(), warden_directory: None, holds: false, growth: None, hint_directory: None }).unwrap();
        let before = broker.stats();
        let mut stream = UnixStream::connect(&endpoint).unwrap();
        stream.set_read_timeout(Some(Duration::from_millis(300))).unwrap();
        writeln!(stream, "{}", fixture["request"]).unwrap();
        let mut answer = String::new();
        BufReader::new(stream).read_line(&mut answer).unwrap();
        assert_eq!(serde_json::from_str::<Value>(&answer).unwrap(), fixture["response"]);
        assert_eq!(broker.stats(), before);
    }

```

The neutral request and expected response are in native-broker-unsupported-fixture.json.
