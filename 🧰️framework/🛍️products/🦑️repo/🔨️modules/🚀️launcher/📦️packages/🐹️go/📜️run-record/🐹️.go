// #region 🧲️Header

// 2026 Ueli Saluz <ueli@semio-tech.com>

// 📜️Run records: every build command keeps its output and log centrally on the machine under its run id; the Go spelling of the TypeScript module `🏃️process/🏗️build/📜️run-record`, proven against the same fixture.

// #endregion 🧲️Header

package launcher

import (
	"crypto/rand"
	"encoding/json"
	"errors"
	"io"
	"os"
	"path/filepath"
	"regexp"
	"strconv"
	"strings"
	"sync"
	"time"
)

const (
	runEnvironmentID        = "SEMIO_RUN_ID"
	runEnvironmentDirectory = "SEMIO_RUN_DIRECTORY"
	runTicketEnvironment    = "SEMIO_TICKET_FOLDER"
	runRecordFile           = "run.json"
	runOutputFile           = "output.log"
	runTicketDirectory      = "🗑️generated"
	runTicketReferenceFile  = "run-references.jsonl"
	runRandomCharacters     = 6
	runMaximumCommand       = 200
	runMaximumOutput        = 268435456
	runPrivateDirectoryMode = 0o700
	runPrivateFileMode      = 0o600
	runTruncatedLine        = "[output log full: the rest of the output is not kept here / Ausgabeprotokoll voll: der Rest der Ausgabe wird hier nicht aufbewahrt]\n"
)

var runIDPattern = regexp.MustCompile(`^[0-9]{8}T[0-9]{9}Z-([1-9][0-9]{0,9})-[a-z0-9]{6}$`)

var runsDirectory = []string{".cache", "f", "runs"}

var runLines = map[string][2]string{
	"run.started":  {"Run {id}: output and log are kept on this machine in {path}", "Lauf {id}: Ausgabe und Protokoll liegen auf dieser Maschine in {path}"},
	"run.finished": {"Run {id} ended with exit code {code}: output and log in {path}", "Lauf {id} endete mit Exit-Code {code}: Ausgabe und Protokoll in {path}"},
}

// 📜️RunRecord is the record of one run, the same JSON as the TypeScript record.
type RunRecord struct {
	Capture      *RunCapture `json:"capture,omitempty"`
	Version      int    `json:"version"`
	ID           string `json:"id"`
	Command      string `json:"command"`
	PID          int    `json:"pid"`
	StartedAtMs  int64  `json:"startedAtMs"`
	State        string `json:"state"`
	Ticket       string `json:"ticket,omitempty"`
	FinishedAtMs *int64 `json:"finishedAtMs,omitempty"`
	ExitCode     *int   `json:"exitCode,omitempty"`
}

// 🎚️RunStreamCapture describes the observed custody of one command stream.
type RunStreamCapture struct {
	Route        string `json:"route"`
	Completeness string `json:"completeness"`
	Reason       string `json:"reason,omitempty"`
}

// 🎛️RunCapture describes the two command streams independently.
type RunCapture struct {
	Stdout RunStreamCapture `json:"stdout"`
	Stderr RunStreamCapture `json:"stderr"`
}

// 📜️RunStart is what a started run hands back: its id, its folder, the file its output goes to and the bilingual line to print.
type RunStart struct {
	ID         string
	Directory  string
	OutputPath string
	Line       string
}

// 🆔️RunID is the run id: the start time to the millisecond, the pid of the starter and six random characters.
func RunID(atMs int64, pid int, random string) (string, error) {
	moment := time.UnixMilli(atMs).UTC()
	id := moment.Format("20060102T150405") + leftPad(strconv.Itoa(moment.Nanosecond()/1000000), 3) + "Z-" + strconv.Itoa(pid) + "-" + random
	if !runIDPattern.MatchString(id) {
		return "", errors.New("a run id of the declared shape required: " + id)
	}
	return id, nil
}

func leftPad(text string, width int) string {
	for len(text) < width {
		text = "0" + text
	}
	return text
}

// 🎲️RunRandom is six random characters of [a-z0-9].
func RunRandom() string {
	bytes := make([]byte, runRandomCharacters)
	_, _ = rand.Read(bytes)
	out := make([]byte, runRandomCharacters)
	for at, value := range bytes {
		out[at] = "0123456789abcdefghijklmnopqrstuvwxyz"[int(value)%36]
	}
	return string(out)
}

// 🗂️RunsDirectory is the central folder of all runs of this machine, below the machine state and outside the replicated worktree.
func RunsDirectory(env Environment, root string) string {
	return MachinePath(env, root, runsDirectory...)
}

// 🗣️RunLine is the bilingual line a run prints, English then German.
func RunLine(key, id, path string, code int) string {
	both := runLines[key]
	say := func(text string) string {
		return strings.NewReplacer("{id}", id, "{path}", path, "{code}", strconv.Itoa(code)).Replace(text)
	}
	return say(both[0]) + " / " + say(both[1])
}

type runWindowsPrivateFacts struct {
	Directory, Reparse, Owner, Protected, Trustee bool
	Count, Kind, Flags, Size                      int
	Mask                                          uint32
}

func runPrivateACLAdmitted(facts runWindowsPrivateFacts) bool {
	if facts.Reparse || !facts.Owner || !facts.Trustee || facts.Count != 1 || facts.Kind != 0 || facts.Mask != 0x1f01ff || facts.Size < 12 {
		return false
	}
	if facts.Directory {
		return facts.Protected && facts.Flags == 3
	}
	return facts.Flags == 0 || facts.Flags == 16
}

func writeRunRecord(storage *runStorage, record any) error {
	text, err := json.Marshal(record)
	if err != nil {
		return err
	}
	file := filepath.Join(storage.path, runRecordFile)
	temporary, err := storage.temporary()
	if err != nil {
		return err
	}
	defer os.Remove(temporary.Name())
	_, writeErr := temporary.Write(append(text, '\n'))
	closeErr := temporary.Close()
	if err := errors.Join(writeErr, closeErr); err != nil {
		return err
	}
	return os.Rename(temporary.Name(), file)
}

// ▶️StartRun opens the record of a run: its folder below the central runs folder, the record as running and, when a ticket folder is named, one reference line (id and path, nothing else) below its `🗑️generated` folder.
func StartRun(env Environment, root, command string, pid int, now func() time.Time, random func() string, ticketFolder string) (RunStart, error) {
	started := now()
	id, err := RunID(started.UnixMilli(), pid, random())
	if err != nil {
		return RunStart{}, err
	}
	directory := filepath.Join(RunsDirectory(env, root), id)
	if err := os.MkdirAll(filepath.Dir(directory), 0o755); err != nil {
		return RunStart{}, err
	}
	storage, err := createRunStorage(directory)
	if err != nil {
		return RunStart{}, err
	}
	defer storage.close()
	output := filepath.Join(directory, runOutputFile)
	handle, err := storage.createOutput()
	if err != nil {
		return RunStart{}, err
	}
	_ = handle.Close()
	if len(command) > runMaximumCommand {
		command = command[:runMaximumCommand]
	}
	record := RunRecord{Version: 1, ID: id, Command: command, PID: pid, StartedAtMs: started.UnixMilli(), State: "running", Ticket: ticketFolder}
	if err := writeRunRecord(storage, record); err != nil {
		return RunStart{}, err
	}
	if ticketFolder != "" {
		folder := filepath.Join(ticketFolder, runTicketDirectory)
		if err := os.MkdirAll(folder, 0o755); err != nil {
			return RunStart{}, err
		}
		reference, _ := json.Marshal(map[string]string{"id": id, "path": directory, "at": started.UTC().Format("2006-01-02T15:04:05.000Z")})
		file, err := os.OpenFile(filepath.Join(folder, runTicketReferenceFile), os.O_CREATE|os.O_APPEND|os.O_WRONLY, 0o644)
		if err != nil {
			return RunStart{}, err
		}
		_, _ = file.Write(append(reference, '\n'))
		_ = file.Close()
	}
	return RunStart{ID: id, Directory: directory, OutputPath: output, Line: RunLine("run.started", id, directory, 0)}, nil
}

// ⏹️FinishRun closes the record of a run folder with its exit code; a folder without a readable record is ignored.
func FinishRun(directory string, exitCode int, now func() time.Time) error {
	storage, err := openRunStorage(directory)
	if err != nil {
		return nil
	}
	defer storage.close()
	text, err := storage.readRecord()
	if err != nil {
		return nil
	}
	var record RunRecord
	if json.Unmarshal(text, &record) != nil || record.Version != 1 {
		return nil
	}
	if record.Capture != nil {
		for _, stream := range []*RunStreamCapture{&record.Capture.Stdout, &record.Capture.Stderr} {
			if stream.Route == "supervisor-pipe" && stream.Completeness == "pending" {
				stream.Completeness, stream.Reason = "unknown", "unsettled"
			}
		}
	}
	finished := now().UnixMilli()
	record.State, record.FinishedAtMs, record.ExitCode = "finished", &finished, &exitCode
	return writeRunRecord(storage, record)
}

// 🔎️RecordableBuildArguments tells whether a build command line is a run that deserves a record: not the help, the version or an empty line, and not a command nested in a run that has one already.
func RecordableBuildArguments(env Environment, args []string) bool {
	if len(args) == 0 || strings.HasPrefix(args[0], "-") || env(runEnvironmentDirectory) != "" {
		return false
	}
	for _, argument := range args {
		if argument == "--" {
			break
		}
		if argument == "--help" || argument == "-h" || argument == "--version" {
			return false
		}
	}
	return true
}

// 🧵️runTee copies what the child writes into the output log of the run, one counter and one lock for both streams, stopped at the bound with one marker line.
type runTee struct {
	lock    sync.Mutex
	file    *os.File
	written int64
	limit   int64
	full    bool
}

func (tee *runTee) copy(bytes []byte) {
	tee.lock.Lock()
	defer tee.lock.Unlock()
	if tee.full {
		return
	}
	if tee.written+int64(len(bytes)) > tee.limit {
		tee.full = true
		_, _ = tee.file.WriteString(runTruncatedLine)
		return
	}
	if _, err := tee.file.Write(bytes); err != nil {
		tee.full = true
		return
	}
	tee.written += int64(len(bytes))
}

type runTeeWriter struct {
	tee  *runTee
	next io.Writer
}

func (writer runTeeWriter) Write(bytes []byte) (int, error) {
	count, err := writer.next.Write(bytes)
	writer.tee.copy(bytes[:count])
	return count, err
}

// 🧵️RunOutputWriters answers the writers a child started by this process writes to: when the environment names a run folder whose record is running and has this process's pid, both streams also land in the output log of the run (no extra process, the copy happens while the launcher forwards); otherwise the streams are returned untouched, so a terminal stays a terminal. The function that closes the log is always safe to call.
func RunOutputWriters(environ []string, pid int, out, errOut *os.File) (io.Writer, io.Writer, func()) {
	return runOutputWriters(environ, pid, out, errOut, runMaximumOutput)
}

func runOutputWriters(environ []string, pid int, out, errOut *os.File, limit int64) (io.Writer, io.Writer, func()) {
	untouched := func() (io.Writer, io.Writer, func()) { return out, errOut, func() {} }
	directory := ""
	for _, entry := range environ {
		if strings.HasPrefix(entry, runEnvironmentDirectory+"=") {
			directory = strings.TrimPrefix(entry, runEnvironmentDirectory+"=")
		}
	}
	if directory == "" {
		return untouched()
	}
	storage, err := openRunStorage(directory)
	if err != nil {
		return untouched()
	}
	text, err := storage.readRecord()
	if err != nil {
		storage.close()
		return untouched()
	}
	var record RunRecord
	if json.Unmarshal(text, &record) != nil || record.PID != pid || record.State != "running" {
		storage.close()
		return untouched()
	}
	file, err := storage.openOutput()
	if err != nil {
		storage.close()
		return untouched()
	}
	if record.Version == 1 && record.ID != "" && record.Capture == nil {
		var fields map[string]json.RawMessage
		if json.Unmarshal(text, &fields) == nil {
			stream := RunStreamCapture{Route: "process-writer", Completeness: "partial", Reason: "child-bypass"}
			fields["capture"], _ = json.Marshal(RunCapture{Stdout: stream, Stderr: stream})
			_ = writeRunRecord(storage, fields)
		}
	}
	tee := &runTee{file: file, limit: limit}
	return runTeeWriter{tee, out}, runTeeWriter{tee, errOut}, func() { _ = file.Close(); storage.close() }
}
