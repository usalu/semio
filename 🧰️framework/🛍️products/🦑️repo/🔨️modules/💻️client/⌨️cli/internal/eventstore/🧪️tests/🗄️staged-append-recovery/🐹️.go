// #region 🧲️Header

// 2026 Ueli Saluz <ueli@semio-tech.com>

// #endregion 🧲️Header

package eventstore

import (
	"bytes"
	"context"
	"encoding/json"
	"os"
	"path/filepath"
	"testing"
)

// #region 🛟️Recovery

func TestStagedAppendRecovery(t *testing.T) {
	for _, test := range []struct {
		name        string
		written     func([]byte) []byte
		wantEvents  int
		wantChanged bool
	}{
		{name: "stage only", written: func([]byte) []byte { return nil }, wantEvents: 1},
		{name: "partial batch", written: func(batch []byte) []byte { return batch[:len(batch)/2] }, wantEvents: 1},
		{name: "complete batch", written: func(batch []byte) []byte { return batch }, wantEvents: 2, wantChanged: true},
	} {
		t.Run(test.name, func(t *testing.T) {
			path := filepath.Join(t.TempDir(), "events.jsonl")
			store := Store{Path: path}
			if _, err := store.Append(context.Background(), []Input{{ID: "first", Kind: "recorded", Data: "first"}}, nil); err != nil {
				t.Fatal(err)
			}
			before, err := os.ReadFile(path)
			if err != nil {
				t.Fatal(err)
			}
			batch := encodedEvent(t, Event{Schema: Schema, Sequence: 2, ID: "second", Kind: "recorded", Data: json.RawMessage(`"second"`)})
			staged := stage{
				Schema:        stageSchema,
				PriorExists:   true,
				PriorSize:     int64(len(before)),
				PriorChecksum: digest(before),
				BatchSize:     len(batch),
				BatchChecksum: digest(batch),
			}
			stageData, err := json.Marshal(staged)
			if err != nil {
				t.Fatal(err)
			}
			if err := os.WriteFile(store.stagePath(), stageData, 0o600); err != nil {
				t.Fatal(err)
			}
			written := test.written(batch)
			if len(written) > 0 {
				file, err := os.OpenFile(path, os.O_APPEND|os.O_WRONLY, 0o644)
				if err != nil {
					t.Fatal(err)
				}
				if _, err := file.Write(written); err != nil {
					file.Close()
					t.Fatal(err)
				}
				if err := file.Close(); err != nil {
					t.Fatal(err)
				}
			}
			events, err := store.Replay(context.Background(), nil)
			if err != nil {
				t.Fatal(err)
			}
			if len(events) != test.wantEvents {
				t.Fatalf("events = %d, want %d", len(events), test.wantEvents)
			}
			after, err := os.ReadFile(path)
			if err != nil {
				t.Fatal(err)
			}
			if bytes.Equal(before, after) != !test.wantChanged {
				t.Fatalf("changed = %t, want %t", !bytes.Equal(before, after), test.wantChanged)
			}
			if _, err := os.Stat(store.stagePath()); !os.IsNotExist(err) {
				t.Fatalf("stage remained: %v", err)
			}
		})
	}
}

func encodedEvent(t *testing.T, event Event) []byte {
	t.Helper()
	event.Checksum = checksum(event)
	var output bytes.Buffer
	if err := json.NewEncoder(&output).Encode(event); err != nil {
		t.Fatal(err)
	}
	return output.Bytes()
}

// #endregion 🛟️Recovery

func TestSupersededStageRecovery(t *testing.T) {
	for _, tc := range []struct {
		name string
		matches bool
		suffix string
		recovered bool
	}{
		{"valid suffix", true, "valid", true},
		{"batch mismatch", false, "valid", false},
		{"incomplete suffix", true, "incomplete", false},
		{"malformed suffix", true, "malformed", false},
	} {
		t.Run(tc.name, func(t *testing.T) {
			path := filepath.Join(t.TempDir(), "events.jsonl")
			store := Store{Path: path}
			_, err := store.Append(context.Background(), []Input{{ID: "first", Kind: "recorded", Data: "first"}, {ID: "staged", Kind: "recorded", Data: "staged"}, {ID: "later", Kind: "recorded", Data: "later"}}, nil)
			if err != nil { t.Fatal(err) }
			journal, err := os.ReadFile(path)
			if err != nil { t.Fatal(err) }
			firstEnd := bytes.IndexByte(journal, '\n') + 1
			batchEnd := firstEnd + bytes.IndexByte(journal[firstEnd:], '\n') + 1
			prefix, batch := journal[:firstEnd], journal[firstEnd:batchEnd]
			checksum := digest(batch)
			if !tc.matches { checksum = digest([]byte("different")) }
			staged := stage{Schema: stageSchema, PriorExists: true, PriorSize: int64(len(prefix)), PriorChecksum: digest(prefix), BatchSize: len(batch), BatchChecksum: checksum}
			stageData, err := json.Marshal(staged)
			if err != nil { t.Fatal(err) }
			if tc.suffix == "incomplete" { journal = journal[:len(journal)-1] }
			if tc.suffix == "malformed" { journal = append(append([]byte{}, journal[:batchEnd]...), []byte("{bad}\n")...) }
			if err := os.WriteFile(path, journal, 0o644); err != nil { t.Fatal(err) }
			if err := os.WriteFile(store.stagePath(), stageData, 0o600); err != nil { t.Fatal(err) }
			events, err := store.Replay(context.Background(), nil)
			if (err == nil) != tc.recovered { t.Fatalf("recovery error = %v", err) }
			if tc.recovered && len(events) != 3 { t.Fatalf("events = %d", len(events)) }
			after, err := os.ReadFile(path)
			if err != nil { t.Fatal(err) }
			if !bytes.Equal(journal, after) { t.Fatal("journal changed") }
			_, err = os.Stat(store.stagePath())
			if tc.recovered && !os.IsNotExist(err) { t.Fatalf("stage remains: %v", err) }
			if !tc.recovered && err != nil { t.Fatalf("stage missing: %v", err) }
		})
	}
}
