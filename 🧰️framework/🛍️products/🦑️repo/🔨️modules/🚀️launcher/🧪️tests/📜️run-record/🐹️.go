// #region 🧲️Header

// 2026 Ueli Saluz <ueli@semio-tech.com>

// 📜️run-record proves that the Go spelling of the run record produces the ids of the language-agnostic fixture of the TypeScript module, writes the same record and the same ticket reference, prints both languages, and that only a real run with no run around it is recorded.

// #endregion 🧲️Header

package launcher

import (
	"encoding/json"
	"io"
	"os"
	"path/filepath"
	"runtime"
	"strings"
	"testing"
	"time"
)

// 🔐️TestWindowsRunACLFixture applies the shared owner and ACE policy without requiring Windows.
func TestWindowsRunACLFixture(t *testing.T) {
	raw, err := os.ReadFile("../../../../../../🔨️modules/🏃️process/🏗️build/📜️run-record/🧪️tests/🧫️fixtures/windows-storage.json")
	if err != nil {
		t.Fatal(err)
	}
	var cases []struct {
		Name     string
		Facts    runWindowsPrivateFacts
		Admitted bool
	}
	if err := json.Unmarshal(raw, &cases); err != nil || len(cases) == 0 {
		t.Fatalf("Windows run-storage fixture unreadable: %v", err)
	}
	for _, row := range cases {
		if got := runPrivateACLAdmitted(row.Facts); got != row.Admitted {
			t.Errorf("%s: got %v, want %v", row.Name, got, row.Admitted)
		}
	}
}

// 🪟️TestWindowsRunRefusesUnprotectedRecords checks that an inherited directory receives no settlement write.
func TestWindowsRunRefusesUnprotectedRecords(t *testing.T) {
	if runtime.GOOS != "windows" {
		return
	}
	path := t.TempDir()
	record := filepath.Join(path, runRecordFile)
	original := []byte("{\"version\":1,\"state\":\"running\"}\n")
	if err := os.WriteFile(record, original, runPrivateFileMode); err != nil {
		t.Fatal(err)
	}
	if err := FinishRun(path, 0, time.Now); err != nil {
		t.Fatal(err)
	}
	if stored, err := os.ReadFile(record); err != nil || string(stored) != string(original) {
		t.Fatalf("unprotected record changed: %v", err)
	}
}

func runEnvironment(values map[string]string) Environment {
	return func(name string) string { return values[name] }
}

// 📜️Every id vector of the fixture is the id of the Go spelling.
func TestRunIDsEqualTheFixture(t *testing.T) {
	raw, err := os.ReadFile("../../../../../../🔨️modules/🏃️process/🏗️build/📜️run-record/🧪️tests/🧫️fixtures/🔣️.json")
	if err != nil {
		t.Skip("the TypeScript fixture is not next to this copy")
	}
	var fixture struct {
		IDs []struct {
			AtMs   int64  `json:"atMs"`
			PID    int    `json:"pid"`
			Random string `json:"random"`
			ID     string `json:"id"`
		} `json:"ids"`
	}
	if json.Unmarshal(raw, &fixture) != nil || len(fixture.IDs) == 0 {
		t.Fatal("fixture unreadable")
	}
	for _, row := range fixture.IDs {
		if got, err := RunID(row.AtMs, row.PID, row.Random); err != nil || got != row.ID {
			t.Fatalf("%+v: got %q (%v)", row, got, err)
		}
	}
	if _, err := RunID(0, 0, "aaaaaa"); err == nil {
		t.Fatal("pid 0 must be refused")
	}
	if _, err := RunID(0, 1, "AAAAAA"); err == nil {
		t.Fatal("upper case must be refused")
	}
}

// 📜️The policy of the Go spelling (pattern, folder, file names, environment names, texts) equals the schema of the TypeScript one.
func TestRunPolicyEqualsTheSchema(t *testing.T) {
	raw, err := os.ReadFile("../../../../../../🔨️modules/🏃️process/🏗️build/📜️run-record/🧬️schema/🔣️.json")
	if err != nil {
		t.Skip("the TypeScript schema is not next to this copy")
	}
	var schema struct {
		Definitions struct {
			Policy struct {
				Const struct {
					Directory            []string `json:"directory"`
					RecordFile           string   `json:"recordFile"`
					OutputFile           string   `json:"outputFile"`
					TicketDirectory      string   `json:"ticketDirectory"`
					TicketReferenceFile  string   `json:"ticketReferenceFile"`
					EnvironmentID        string   `json:"environmentId"`
					EnvironmentDirectory string   `json:"environmentDirectory"`
					IDPattern            string   `json:"idPattern"`
					RandomCharacters     int      `json:"randomCharacters"`
					MaximumCommand       int      `json:"maximumCommandCharacters"`
					MaximumOutput        int64    `json:"maximumOutputBytes"`
					TruncatedLine        string   `json:"truncatedLine"`
					PrivateStorage       struct {
						DirectoryMode uint32 `json:"directoryMode"`
						FileMode      uint32 `json:"fileMode"`
					} `json:"privateStorage"`
				} `json:"const"`
			} `json:"Policy"`
			Messages struct {
				Const struct {
					Messages map[string]map[string]string `json:"messages"`
				} `json:"const"`
			} `json:"Messages"`
		} `json:"definitions"`
	}
	if json.Unmarshal(raw, &schema) != nil {
		t.Fatal("schema unreadable")
	}
	p := schema.Definitions.Policy.Const
	if p.PrivateStorage.DirectoryMode != runPrivateDirectoryMode || p.PrivateStorage.FileMode != runPrivateFileMode {
		t.Fatalf("declared private modes %+v differ from Go", p.PrivateStorage)
	}
	if strings.Join(p.Directory, "/") != strings.Join(runsDirectory, "/") || p.RecordFile != runRecordFile || p.OutputFile != runOutputFile || p.TicketDirectory != runTicketDirectory || p.TicketReferenceFile != runTicketReferenceFile || p.EnvironmentID != runEnvironmentID || p.EnvironmentDirectory != runEnvironmentDirectory || p.IDPattern != runIDPattern.String() || p.RandomCharacters != runRandomCharacters || p.MaximumCommand != runMaximumCommand || p.MaximumOutput != runMaximumOutput || p.TruncatedLine != runTruncatedLine {
		t.Fatalf("declared %+v differs from the Go spelling", p)
	}
	for key, both := range runLines {
		if schema.Definitions.Messages.Const.Messages[key]["en"] != both[0] || schema.Definitions.Messages.Const.Messages[key]["de"] != both[1] {
			t.Fatalf("text %s differs", key)
		}
	}
}

// 📜️A started run writes the record the TypeScript reader expects, below the declared machine state, prints both languages and keeps only a reference in the ticket; the finish closes it with the exit code.
func TestStartRunWritesTheCentralRecord(t *testing.T) {
	state, checkout, ticket := shortStateDirectory(t), t.TempDir(), filepath.Join(t.TempDir(), "ticket")
	env := runEnvironment(map[string]string{machineStateEnvironment: state})
	at := time.UnixMilli(1796000000123)
	run, err := StartRun(env, checkout, "repo run a:b", 4242, func() time.Time { return at }, func() string { return "k3j9x1" }, ticket)
	if err != nil {
		t.Fatal(err)
	}
	if run.ID != "20261130T005320123Z-4242-k3j9x1" || run.Directory != filepath.Join(state, "f", "runs", run.ID) {
		t.Fatalf("run %+v", run)
	}
	if !strings.Contains(run.Line, run.ID) || !strings.Contains(run.Line, run.Directory) || !strings.Contains(run.Line, " / Lauf ") {
		t.Fatalf("line %q", run.Line)
	}
	if _, err := os.Stat(filepath.Join(checkout, ".cache")); err == nil {
		t.Fatal("nothing may be written below the checkout")
	}
	read := func() map[string]any {
		var record map[string]any
		text, err := os.ReadFile(filepath.Join(run.Directory, "run.json"))
		if err != nil || json.Unmarshal(text, &record) != nil {
			t.Fatal("record unreadable")
		}
		return record
	}
	if record := read(); record["state"] != "running" || record["id"] != run.ID || record["pid"] != float64(4242) || record["command"] != "repo run a:b" || record["startedAtMs"] != float64(1796000000123) || record["ticket"] != ticket {
		t.Fatalf("record %v", record)
	}
	entries, _ := os.ReadDir(ticket)
	inside, _ := os.ReadDir(filepath.Join(ticket, "🗑️generated"))
	if len(entries) != 1 || len(inside) != 1 || inside[0].Name() != "run-references.jsonl" {
		t.Fatalf("the ticket holds more than the reference: %v %v", entries, inside)
	}
	if err := FinishRun(run.Directory, 3, func() time.Time { return at.Add(5 * time.Second) }); err != nil {
		t.Fatal(err)
	}
	if _, err := StartRun(env, checkout, "replacement", 4242, func() time.Time { return at }, func() string { return "k3j9x1" }, ticket); !os.IsExist(err) {
		t.Fatalf("existing run must be refused: %v", err)
	}
	if runtime.GOOS == "windows" {
		owned, err := openRunStorage(run.Directory)
		if err != nil {
			t.Fatal(err)
		}
		defer owned.close()
		if _, err := owned.readRecord(); err != nil {
			t.Fatal(err)
		}
		output, err := owned.openOutput()
		if err != nil {
			t.Fatal(err)
		}
		if err := output.Close(); err != nil {
			t.Fatal(err)
		}
	} else {
		for path, mode := range map[string]os.FileMode{run.Directory: runPrivateDirectoryMode, run.OutputPath: runPrivateFileMode, filepath.Join(run.Directory, runRecordFile): runPrivateFileMode} {
			info, err := os.Stat(path)
			if err != nil || info.Mode().Perm() != mode {
				t.Fatalf("private storage mode for %s: %v (%v)", path, info, err)
			}
		}
	}
	if record := read(); record["state"] != "finished" || record["exitCode"] != float64(3) || record["finishedAtMs"] != float64(1796000005123) {
		t.Fatalf("finished record %v", record)
	}
	if err := FinishRun(filepath.Join(state, "missing"), 0, time.Now); err != nil {
		t.Fatal("a folder without a record is ignored")
	}
}

// 📜️Help, version, an empty line and a command nested in a run are not recorded; a real command is.
func TestOnlyARealRunWithNoRunAroundIsRecorded(t *testing.T) {
	none, nested := runEnvironment(nil), runEnvironment(map[string]string{runEnvironmentDirectory: "/x"})
	cases := []struct {
		env  Environment
		args []string
		want bool
	}{
		{none, []string{"run", "a:b"}, true},
		{none, []string{"test-file", "--json", "--", "x.ts"}, true},
		{none, nil, false},
		{none, []string{"--version"}, false},
		{none, []string{"run", "--help"}, false},
		{none, []string{"land", "-h"}, false},
		{none, []string{"exec", "--", "tool", "--help"}, true},
		{nested, []string{"run", "a:b"}, false},
	}
	for _, row := range cases {
		if got := RecordableBuildArguments(row.env, row.args); got != row.want {
			t.Fatalf("%v: got %v want %v", row.args, got, row.want)
		}
	}
}

// 🧵️A child that the launcher forwards writes both streams into the output log of its run, in order per stream, and still to the real streams; another pid, a finished run or no variable leave the streams untouched; the log stops at its bound with the marker line.
func TestRunChildOutputLandsInTheLog(t *testing.T) {
	if runtime.GOOS == "windows" {
		t.Skip("the child is a POSIX shell")
	}
	state, checkout := t.TempDir(), t.TempDir()
	env := runEnvironment(map[string]string{machineStateEnvironment: state})
	at := time.UnixMilli(1796000000123)
	run, err := StartRun(env, checkout, "repo run a:b", os.Getpid(), func() time.Time { return at }, func() string { return "tee000" }, "")
	if err != nil {
		t.Fatal(err)
	}
	environ := append(os.Environ(), runEnvironmentID+"="+run.ID, runEnvironmentDirectory+"="+run.Directory)
	if err := RunChild("/bin/sh", []string{"sh", "-c", "echo out-line; echo err-line 1>&2; echo more"}, environ); err != nil {
		t.Fatal(err)
	}
	text, _ := os.ReadFile(run.OutputPath)
	if !strings.Contains(string(text), "out-line\n") || !strings.Contains(string(text), "err-line\n") || !strings.Contains(string(text), "more\n") {
		t.Fatalf("output log %q", text)
	}
	stranger, err := StartRun(env, checkout, "other", os.Getpid()+1, func() time.Time { return at.Add(time.Second) }, func() string { return "tee001" }, "")
	if err != nil {
		t.Fatal(err)
	}
	if out, errOut, closeLog := RunOutputWriters([]string{runEnvironmentDirectory + "=" + stranger.Directory}, os.Getpid(), os.Stdout, os.Stderr); out != io.Writer(os.Stdout) || errOut != io.Writer(os.Stderr) {
		t.Fatal("a run of another process must not be copied into")
	} else {
		closeLog()
	}
	if err := FinishRun(run.Directory, 0, time.Now); err != nil {
		t.Fatal(err)
	}
	stored, err := os.ReadFile(filepath.Join(run.Directory, runRecordFile))
	if err != nil {
		t.Fatal(err)
	}
	raw, err := os.ReadFile("../../../../../../🔨️modules/🏃️process/🏗️build/📜️run-record/🧪️tests/🧫️fixtures/capture.json")
	if err != nil {
		t.Fatal(err)
	}
	var record RunRecord
	var fixture struct {
		Cases []struct {
			Expected RunCapture `json:"expected"`
		} `json:"cases"`
	}
	if json.Unmarshal(stored, &record) != nil || json.Unmarshal(raw, &fixture) != nil || record.Capture == nil {
		t.Fatal("run capture evidence is missing")
	}
	cases := 0
	for _, row := range fixture.Cases {
		if row.Expected.Stdout.Route == "process-writer" {
			cases++
			if *record.Capture != row.Expected {
				t.Fatalf("capture %+v, expected %+v", *record.Capture, row.Expected)
			}
		}
	}
	if cases != 1 {
		t.Fatalf("expected one process-writer fixture, got %d", cases)
	}
	if out, _, closeLog := RunOutputWriters(environ, os.Getpid(), os.Stdout, os.Stderr); out != io.Writer(os.Stdout) {
		t.Fatal("a finished run must not be copied into")
	} else {
		closeLog()
	}
	if out, _, closeLog := RunOutputWriters(nil, os.Getpid(), os.Stdout, os.Stderr); out != io.Writer(os.Stdout) {
		t.Fatal("no variable, no copy")
	} else {
		closeLog()
	}
	bounded, _ := StartRun(env, checkout, "bounded", os.Getpid(), func() time.Time { return at.Add(2 * time.Second) }, func() string { return "tee002" }, "")
	null, err := os.OpenFile(os.DevNull, os.O_WRONLY, 0)
	if err != nil {
		t.Fatal(err)
	}
	defer null.Close()
	out, _, closeLog := runOutputWriters([]string{runEnvironmentDirectory + "=" + bounded.Directory}, os.Getpid(), null, null, 10)
	_, _ = out.Write([]byte("12345"))
	_, _ = out.Write([]byte("678901"))
	_, _ = out.Write([]byte("x"))
	closeLog()
	capped, _ := os.ReadFile(bounded.OutputPath)
	if !strings.HasPrefix(string(capped), "12345"+runTruncatedLine) || strings.HasSuffix(string(capped), "x") {
		t.Fatalf("bounded log %q", capped)
	}
}
