package events

import (
	bufio "bufio"
	bytes "bytes"
	context "context"
	sha256 "crypto/sha256"
	hex "encoding/hex"
	json "encoding/json"
	errors "errors"
	fmt "fmt"
	io "io"
	os "os"
	filepath "path/filepath"
	runtime "runtime"
	"time"
	"unicode/utf16"
)

// #region 🗄️Store

const (
	Schema         = "semio.event/1"
	stageSchema    = "semio.event.stage/1"
	MaxEventSize   = 1 << 20
	MaxBatchSize   = 64 << 20
	MaxBatchEvents = 100_000
)

var (
	ErrDuplicate = errors.New("duplicate event")
	ErrCorrupt   = errors.New("corrupt event log")
	ErrTooLarge  = errors.New("event exceeds maximum size")
)

// 🧾️StoreEvent is one committed record of the append-only log.
type StoreEvent struct {
	Schema   string          `json:"schema"`
	Sequence uint64          `json:"sequence"`
	ID       string          `json:"id"`
	Kind     string          `json:"kind"`
	Data     json.RawMessage `json:"data"`
	Checksum string          `json:"checksum"`
}

// 📨️Input is an uncommitted record offered to the log.
type Input struct {
	ID   string
	Kind string
	Data interface{}
}

// ⏳️Progress reports one step of an append or replay.
type Progress struct {
	Current int
	Total   int
	Step    string
}

// 🗄️Store is a recoverable append-only JSONL log with deterministic replay.
type Store struct{ Path string }

type stage struct {
	Schema        string `json:"schema"`
	PriorExists   bool   `json:"priorExists"`
	PriorSize     int64  `json:"priorSize"`
	PriorChecksum string `json:"priorChecksum"`
	BatchSize     int    `json:"batchSize"`
	BatchChecksum string `json:"batchChecksum"`
}

// ➕️Append stages, writes and syncs a batch, leaving the prior log untouched on any failure.
func (store Store) Append(ctx context.Context, inputs []Input, progress func(Progress)) ([]StoreEvent, error) {
	if store.Path == "" {
		return nil, errors.New("event log path is required")
	}
	lock, err := store.acquire(ctx, len(inputs) > 0, progress)
	if err != nil {
		return nil, err
	}
	if lock == nil {
		return []StoreEvent{}, nil
	}
	defer lock.Close()
	if err := store.recover(ctx); err != nil {
		return nil, err
	}
	existing, err := store.replay(ctx, nil)
	if err != nil && !os.IsNotExist(err) {
		return nil, err
	}
	if len(inputs) > MaxBatchEvents {
		return nil, fmt.Errorf("%w: %d events > %d", ErrTooLarge, len(inputs), MaxBatchEvents)
	}
	seen := make(map[string]struct{}, len(existing)+len(inputs))
	for _, item := range existing {
		seen[item.ID] = struct{}{}
	}
	created := make([]StoreEvent, 0, len(inputs))
	var batch bytes.Buffer
	encoder := json.NewEncoder(&batch)
	for index, input := range inputs {
		if err := ctx.Err(); err != nil {
			return nil, err
		}
		if input.ID == "" || input.Kind == "" {
			return nil, errors.New("event id and kind are required")
		}
		if _, duplicate := seen[input.ID]; duplicate {
			return nil, fmt.Errorf("%w: %s", ErrDuplicate, input.ID)
		}
		data, err := json.Marshal(input.Data)
		if err != nil {
			return nil, err
		}
		if len(data) > MaxEventSize {
			return nil, fmt.Errorf("%w: %d > %d", ErrTooLarge, len(data), MaxEventSize)
		}
		event := StoreEvent{Schema: Schema, Sequence: uint64(len(existing) + index + 1), ID: input.ID, Kind: input.Kind, Data: data}
		event.Checksum = Checksum(event)
		if err := encoder.Encode(event); err != nil {
			return nil, err
		}
		if batch.Len() > MaxBatchSize {
			return nil, fmt.Errorf("%w: batch > %d", ErrTooLarge, MaxBatchSize)
		}
		created = append(created, event)
		seen[input.ID] = struct{}{}
		report(progress, Progress{Current: index + 1, Total: len(inputs), Step: "encoded"})
	}
	if err := ctx.Err(); err != nil {
		return nil, err
	}
	if len(created) == 0 {
		return created, nil
	}
	prior, err := inspectPrior(store.Path)
	if err != nil {
		return nil, err
	}
	staged := stage{
		Schema:        stageSchema,
		PriorExists:   prior.exists,
		PriorSize:     prior.size,
		PriorChecksum: prior.checksum,
		BatchSize:     batch.Len(),
		BatchChecksum: Digest(batch.Bytes()),
	}
	if err := store.writeStage(staged); err != nil {
		return nil, err
	}
	report(progress, Progress{Current: 0, Total: len(created), Step: "staged"})
	if err := ctx.Err(); err != nil {
		return nil, errors.Join(err, store.rollback(staged))
	}
	output, err := os.OpenFile(store.Path, os.O_CREATE|os.O_APPEND|os.O_WRONLY, 0o644)
	if err != nil {
		return nil, errors.Join(err, store.rollback(staged))
	}
	written, writeErr := output.Write(batch.Bytes())
	if writeErr == nil && written != batch.Len() {
		writeErr = io.ErrShortWrite
	}
	report(progress, Progress{Current: written, Total: batch.Len(), Step: "appended"})
	if writeErr == nil {
		writeErr = ctx.Err()
	}
	if writeErr == nil {
		writeErr = output.Sync()
	}
	if writeErr == nil {
		report(progress, Progress{Current: len(created), Total: len(created), Step: "synced"})
		writeErr = ctx.Err()
	}
	closeErr := output.Close()
	if writeErr == nil {
		writeErr = closeErr
	}
	if writeErr != nil {
		return nil, errors.Join(writeErr, store.rollback(staged))
	}
	_ = os.Remove(store.stagePath())
	_ = syncDirectory(filepath.Dir(store.Path))
	report(progress, Progress{Current: len(created), Total: len(created), Step: "committed"})
	return created, nil
}

func (store Store) writeStage(value stage) error {
	next := store.stagePath() + ".next"
	_ = os.Remove(next)
	output, err := os.OpenFile(next, os.O_CREATE|os.O_EXCL|os.O_WRONLY, 0o600)
	if err != nil {
		return err
	}
	encoded, err := json.Marshal(value)
	if err == nil {
		_, err = output.Write(append(encoded, '\n'))
	}
	if err == nil {
		err = output.Sync()
	}
	closeErr := output.Close()
	if err == nil {
		err = closeErr
	}
	if err != nil {
		_ = os.Remove(next)
		return err
	}
	if err := os.Rename(next, store.stagePath()); err != nil {
		_ = os.Remove(next)
		return err
	}
	return syncDirectory(filepath.Dir(store.Path))
}

type priorState struct {
	exists   bool
	size     int64
	checksum string
}

func inspectPrior(path string) (priorState, error) {
	file, err := os.Open(path)
	if os.IsNotExist(err) {
		return priorState{checksum: Digest(nil)}, nil
	}
	if err != nil {
		return priorState{}, err
	}
	defer file.Close()
	info, err := file.Stat()
	if err != nil {
		return priorState{}, err
	}
	hash := sha256.New()
	if _, err := io.Copy(hash, file); err != nil {
		return priorState{}, err
	}
	return priorState{exists: true, size: info.Size(), checksum: hex.EncodeToString(hash.Sum(nil))}, nil
}

func (store Store) recover(ctx context.Context) error {
	if err := ctx.Err(); err != nil {
		return err
	}
	_ = os.Remove(store.stagePath() + ".next")
	data, err := os.ReadFile(store.stagePath())
	if os.IsNotExist(err) {
		return nil
	}
	if err != nil {
		return err
	}
	var staged stage
	if err := json.Unmarshal(data, &staged); err != nil || staged.Schema != stageSchema || staged.PriorSize < 0 || staged.BatchSize <= 0 {
		return fmt.Errorf("%w: invalid append stage", ErrCorrupt)
	}
	file, err := os.OpenFile(store.Path, os.O_RDWR, 0o644)
	if os.IsNotExist(err) && !staged.PriorExists {
		return os.Remove(store.stagePath())
	}
	if err != nil {
		return fmt.Errorf("%w: staged log missing: %v", ErrCorrupt, err)
	}
	defer file.Close()
	info, err := file.Stat()
	if err != nil {
		return err
	}
	if info.Size() < staged.PriorSize {
		return fmt.Errorf("%w: staged append size", ErrCorrupt)
	}
	prefix := sha256.New()
	if _, err := io.CopyN(prefix, file, staged.PriorSize); err != nil && !errors.Is(err, io.EOF) {
		return err
	}
	if hex.EncodeToString(prefix.Sum(nil)) != staged.PriorChecksum {
		return fmt.Errorf("%w: staged append prefix", ErrCorrupt)
	}
	committed := false
	if info.Size()-staged.PriorSize >= int64(staged.BatchSize) {
		segment := make([]byte, staged.BatchSize)
		if _, err := file.ReadAt(segment, staged.PriorSize); err != nil {
			return err
		}
		committed = Digest(segment) == staged.BatchChecksum
	}
	if err := ctx.Err(); err != nil {
		return err
	}
	if info.Size()-staged.PriorSize > int64(staged.BatchSize) {
		if !committed {
			return fmt.Errorf("%w: staged append batch", ErrCorrupt)
		}
		if _, err := store.replay(ctx, nil); err != nil {
			return err
		}
	}
	if !committed && info.Size() != staged.PriorSize {
		if err := file.Truncate(staged.PriorSize); err != nil {
			return err
		}
		if err := file.Sync(); err != nil {
			return err
		}
	}
	if !staged.PriorExists && staged.PriorSize == 0 && !committed {
		if err := file.Close(); err != nil {
			return err
		}
		if err := os.Remove(store.Path); err != nil && !os.IsNotExist(err) {
			return err
		}
	}
	if err := os.Remove(store.stagePath()); err != nil {
		return err
	}
	return syncDirectory(filepath.Dir(store.Path))
}

func (store Store) rollback(staged stage) error {
	file, err := os.OpenFile(store.Path, os.O_RDWR, 0o644)
	if os.IsNotExist(err) && !staged.PriorExists {
		_ = os.Remove(store.stagePath())
		return nil
	}
	if err != nil {
		return err
	}
	if err := file.Truncate(staged.PriorSize); err != nil {
		file.Close()
		return err
	}
	if err := file.Sync(); err != nil {
		file.Close()
		return err
	}
	if err := file.Close(); err != nil {
		return err
	}
	if !staged.PriorExists {
		if err := os.Remove(store.Path); err != nil && !os.IsNotExist(err) {
			return err
		}
	}
	if err := os.Remove(store.stagePath()); err != nil && !os.IsNotExist(err) {
		return err
	}
	return syncDirectory(filepath.Dir(store.Path))
}

func (store Store) stagePath() string { return store.Path + ".stage" }

func syncDirectory(path string) error {
	if runtime.GOOS == "windows" {
		return nil
	}
	directory, err := os.Open(path)
	if err != nil {
		return err
	}
	defer directory.Close()
	return directory.Sync()
}

// ⏪️Replay recovers any interrupted append, then reads and validates the whole log.
func (store Store) Replay(ctx context.Context, progress func(Progress)) ([]StoreEvent, error) {
	if store.Path == "" {
		return nil, errors.New("event log path is required")
	}
	lock, err := store.acquire(ctx, false, progress)
	if err != nil {
		return nil, err
	}
	if lock == nil {
		return nil, &os.PathError{Op: "open", Path: store.Path, Err: os.ErrNotExist}
	}
	defer lock.Close()
	if err := store.recover(ctx); err != nil {
		return nil, err
	}
	return store.replay(ctx, progress)
}

func (store Store) replay(ctx context.Context, progress func(Progress)) ([]StoreEvent, error) {
	file, err := os.Open(store.Path)
	if err != nil {
		return nil, err
	}
	defer file.Close()
	reader := bufio.NewReaderSize(file, 64*1024)
	var events []StoreEvent
	seen := map[string]struct{}{}
	for {
		if err := ctx.Err(); err != nil {
			return nil, err
		}
		line, readErr := reader.ReadBytes('\n')
		if len(line) > MaxEventSize*2 {
			return nil, fmt.Errorf("%w: encoded event too large", ErrCorrupt)
		}
		if len(line) > 0 {
			if errors.Is(readErr, io.EOF) && line[len(line)-1] != '\n' {
				return nil, fmt.Errorf("%w: incomplete event at sequence %d", ErrCorrupt, len(events)+1)
			}
			var event StoreEvent
			if err := json.Unmarshal(line, &event); err != nil {
				return nil, fmt.Errorf("%w at sequence %d: %v", ErrCorrupt, len(events)+1, err)
			}
			expected := uint64(len(events) + 1)
			if event.Schema != Schema || event.Sequence != expected || event.ID == "" || event.Kind == "" || event.Checksum != Checksum(event) {
				return nil, fmt.Errorf("%w at sequence %d", ErrCorrupt, expected)
			}
			if _, duplicate := seen[event.ID]; duplicate {
				return nil, fmt.Errorf("%w: %s", ErrDuplicate, event.ID)
			}
			seen[event.ID] = struct{}{}
			events = append(events, event)
			report(progress, Progress{Current: len(events), Step: "replayed"})
		}
		if errors.Is(readErr, io.EOF) {
			break
		}
		if readErr != nil {
			return nil, readErr
		}
	}
	return events, nil
}

// 🔏️Checksum is the sha256 identity of a record over schema, sequence, id, kind and data.
func Checksum(event StoreEvent) string {
	value := sha256.New()
	fmt.Fprintf(value, "%s\x00%d\x00%s\x00%s\x00", event.Schema, event.Sequence, event.ID, event.Kind)
	value.Write(event.Data)
	return hex.EncodeToString(value.Sum(nil))
}

// 🧮️Digest is the hex sha256 of raw bytes.
func Digest(data []byte) string {
	value := sha256.Sum256(data)
	return hex.EncodeToString(value[:])
}

func report(progress func(Progress), value Progress) {
	if progress != nil {
		progress(value)
	}
}

// #endregion 🗄️Store

const eventLockSuffix = ".lock"
const eventWaitStep = "waiting"
const eventLockRetry = 20 * time.Millisecond

func (store *Store) acquire(ctx context.Context, write bool, progress func(Progress)) (*os.File, error) {
	if err := ctx.Err(); err != nil {
		return nil, err
	}
	if !filepath.IsAbs(store.Path) {
		cwd, err := os.Getwd()
		if err != nil {
			return nil, err
		}
		store.Path = cwd + string(os.PathSeparator) + store.Path
	}
	lockPath := store.Path + eventLockSuffix
	history := []string{store.Path, store.stagePath(), store.stagePath() + ".next"}
	if !write {
		present := false
		for _, path := range append(history, lockPath) {
			_, err := os.Lstat(path)
			if err == nil {
				present = true
				break
			}
			if !os.IsNotExist(err) {
				return nil, err
			}
		}
		if !present {
			return nil, nil
		}
	}
	if len(utf16.Encode([]rune(lockPath))) > 256 {
		return nil, fmt.Errorf("event log lock path exceeds 256 UTF-16 units")
	}
	if write {
		parent, _ := filepath.Split(lockPath)
		if err := os.MkdirAll(parent, 0o755); err != nil {
			return nil, err
		}
	}
	if err := ctx.Err(); err != nil {
		return nil, err
	}
	file, err := openEventLock(lockPath)
	if err != nil {
		return nil, err
	}
	if err := waitEventLock(ctx, file, lockPath, progress); err != nil {
		file.Close()
		return nil, err
	}
	for _, path := range history {
		if err := verifyEventHistory(path); err != nil {
			file.Close()
			return nil, err
		}
	}
	return file, nil
}

func waitEventLock(ctx context.Context, file *os.File, path string, progress func(Progress)) error {
	if err := verifyEventLock(file, path); err != nil {
		return err
	}
	var ticker *time.Ticker
	for {
		if err := ctx.Err(); err != nil {
			return err
		}
		taken, err := tryEventLock(file)
		if err != nil {
			return err
		}
		if taken {
			if err := ctx.Err(); err != nil {
				return err
			}
			return verifyEventLock(file, path)
		}
		if ticker == nil {
			report(progress, Progress{Step: eventWaitStep})
			ticker = time.NewTicker(eventLockRetry)
			defer ticker.Stop()
		}
		select {
		case <-ctx.Done():
			return ctx.Err()
		case <-ticker.C:
		}
	}
}

func verifyEventLock(file *os.File, path string) error {
	opened, err := file.Stat()
	if err != nil {
		return err
	}
	named, err := os.Lstat(path)
	if err != nil {
		return err
	}
	if !opened.Mode().IsRegular() || !named.Mode().IsRegular() || !os.SameFile(opened, named) {
		return fmt.Errorf("original physical event log lock file required: %s", path)
	}
	return verifyEventLinks(path, opened)
}

func verifyEventHistory(path string) error {
	info, err := os.Lstat(path)
	if os.IsNotExist(err) {
		return nil
	}
	if err != nil {
		return err
	}
	if !info.Mode().IsRegular() {
		return fmt.Errorf("original physical event log file required: %s", path)
	}
	return verifyEventLinks(path, info)
}
