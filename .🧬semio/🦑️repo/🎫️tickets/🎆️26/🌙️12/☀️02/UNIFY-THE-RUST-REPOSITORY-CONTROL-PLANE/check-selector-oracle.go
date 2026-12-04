package testrunner

import (
	"encoding/json"
	"fmt"
	"os"
	"reflect"
	"strings"
	"testing"
)

func TestSelectorVectors(t *testing.T) {
	var document struct {
		Snapshot FilesystemSnapshot
		Vectors  []struct {
			ID                        string
			Operands, Lines, Problems []string
		}
	}
	raw, err := os.ReadFile(os.Getenv("SEMIO_SCOPE_FIXTURE"))
	if err != nil {
		t.Fatal(err)
	}
	if err := json.Unmarshal(raw, &document); err != nil {
		t.Fatal(err)
	}
	for _, row := range document.Vectors {
		lines, problems := []string{}, []string{}
		scopes, err := document.Snapshot.ResolveTestScopes(row.Operands, PendingIdentity{}, PendingIdentity{})
		if err != nil {
			problems = append(problems, err.Error())
		} else {
			plan := document.Snapshot.PlanScopes(scopes)
			problems = append(problems, plan.Problems...)
			for _, run := range plan.Invocations {
				lines = append(lines, fmt.Sprintf("Running: %s (in %s)", strings.Join(run.Argv, " "), run.Cwd))
			}
		}
		if !reflect.DeepEqual(lines, row.Lines) || !reflect.DeepEqual(problems, row.Problems) {
			t.Errorf("%s: %v, %v", row.ID, lines, problems)
		}
	}
}
