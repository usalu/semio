// 🧪️ Runs the authored snapshot vectors through the repository's independent Go planner.
package cli

import (
	"encoding/json"
	"os"
	"reflect"
	"testing"
)

func TestSharedEntityURIVectors(t *testing.T) {
	type result struct {
		Lines    []string `json:"lines"`
		Problems []string `json:"problems"`
	}
	var fixture struct {
		Snapshot json.RawMessage `json:"snapshot"`
		Vectors  []struct {
			ID       string   `json:"id"`
			Operands []string `json:"operands"`
			result
		} `json:"vectors"`
	}
	bytes, err := os.ReadFile(os.Getenv("SEMIO_TEST_URI_VECTORS"))
	if err != nil {
		t.Fatal(err)
	}
	if err := json.Unmarshal(bytes, &fixture); err != nil {
		t.Fatal(err)
	}
	for _, row := range fixture.Vectors {
		t.Run(row.ID, func(t *testing.T) {
			actual, err := TestVerbLines(string(fixture.Snapshot), row.Operands)
			if err != nil {
				t.Fatal(err)
			}
			var decoded result
			if err := json.Unmarshal([]byte(actual), &decoded); err != nil {
				t.Fatal(err)
			}
			if !reflect.DeepEqual(decoded, row.result) {
				t.Fatalf("got %s; expected %+v", actual, row.result)
			}
		})
	}
}
