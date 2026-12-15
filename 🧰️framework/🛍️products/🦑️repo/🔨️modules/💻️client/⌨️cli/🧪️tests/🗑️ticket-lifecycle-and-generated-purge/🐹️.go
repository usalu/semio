// #region 🧲️Header

// 2025-2026 Ueli Saluz <ueli@semio-tech.com>

// Ticket lifecycle without side documents and generated output purge at close.

// #endregion 🧲️Header

package client

import (
	"bytes"
	"encoding/json"
	"os"
	"os/exec"
	"path/filepath"
	"testing"
	"time"
)

func setupTicketDir(t *testing.T) (string, string) {
	t.Helper()
	tmpDir := t.TempDir()
	now := time.Now().UTC()
	ticketDir := filepath.Join(tmpDir, ".🧬semio", "🦑️repo", "🎫️tickets",
		FormatYearDir(now.Year()%100),
		FormatMonthDir(int(now.Month())),
		FormatDayDir(now.Day()),
		"TEST-TICKET")
	if err := os.MkdirAll(ticketDir, 0755); err != nil {
		t.Fatal(err)
	}
	ticketJSON := filepath.Join(ticketDir, "🎫️ticket.json")
	initialTicket := `{"title":"Test Ticket","status":"open","goal":"TEST/GOAL"}`
	if err := os.WriteFile(ticketJSON, []byte(initialTicket), 0644); err != nil {
		t.Fatal(err)
	}
	return tmpDir, ticketJSON
}

func setupLifecycleTicket(t *testing.T, status TicketStatus) (*Ticket, string) {
	t.Helper()
	tmpDir := t.TempDir()
	oldRoot := rootDir
	rootDir = tmpDir
	t.Cleanup(func() { rootDir = oldRoot })
	ticket := &Ticket{
		Year:       26,
		Month:      8,
		Day:        26,
		Slug:       "TICKET-LIFECYCLE",
		Title:      "Ticket Lifecycle",
		Status:     status,
		Goal:       "TEST/GOAL",
		FolderPath: GetTicketPath(26, 8, 26, "TICKET-LIFECYCLE"),
		JsonPath:   GetTicketJsonPath(26, 8, 26, "TICKET-LIFECYCLE"),
		Interactions: []Interaction{{
			Kind: "ticket.open",
			Date: "2026-08-26 00:00:00",
		}},
	}
	if err := os.MkdirAll(ticket.FolderPath, 0755); err != nil {
		t.Fatal(err)
	}
	data, err := json.Marshal(ticket)
	if err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile(ticket.JsonPath, data, 0644); err != nil {
		t.Fatal(err)
	}
	return ticket, tmpDir
}

func ticketFolderEntries(t *testing.T, ticket *Ticket) []string {
	t.Helper()
	entries, err := os.ReadDir(ticket.FolderPath)
	if err != nil {
		t.Fatal(err)
	}
	names := make([]string, 0, len(entries))
	for _, entry := range entries {
		names = append(names, entry.Name())
	}
	return names
}

func TestTicketUnmarshalRequiresExplicitValidStatus(t *testing.T) {
	for _, test := range []struct {
		name    string
		payload string
		wantErr bool
	}{
		{name: "open", payload: `{"title":"Ticket","status":"open"}`},
		{name: "closed", payload: `{"title":"Ticket","status":"closed"}`},
		{name: "missing", payload: `{"title":"Ticket"}`, wantErr: true},
		{name: "empty", payload: `{"title":"Ticket","status":""}`, wantErr: true},
		{name: "unknown", payload: `{"title":"Ticket","status":"paused"}`, wantErr: true},
	} {
		t.Run(test.name, func(t *testing.T) {
			var ticket Ticket
			err := json.Unmarshal([]byte(test.payload), &ticket)
			if (err != nil) != test.wantErr {
				t.Fatalf("json.Unmarshal() error = %v, wantErr %v", err, test.wantErr)
			}
		})
	}
}

func TestTicketLifecycleRejectsInvalidStatusWithoutMutation(t *testing.T) {
	ticket, _ := setupLifecycleTicket(t, TicketStatusOpen)
	manifest := []byte("preserve manifest")
	if err := os.WriteFile(ticket.JsonPath, manifest, 0644); err != nil {
		t.Fatal(err)
	}
	ticket.Status = TicketStatus("paused")
	if _, err := json.Marshal(ticket); err == nil {
		t.Fatal("json.Marshal() accepted an invalid status")
	}
	if err := SaveTicket(ticket); err == nil {
		t.Fatal("SaveTicket() accepted an invalid status")
	}
	if data, err := os.ReadFile(ticket.JsonPath); err != nil || !bytes.Equal(data, manifest) {
		t.Fatalf("invalid SaveTicket() changed manifest: %q, %v", data, err)
	}
	beforeInteractions := len(ticket.Interactions)
	if err := FinishTicket(ticket, "done", []string{"changed.txt"}, true, false); err == nil {
		t.Fatal("FinishTicket() accepted an invalid status")
	}
	if err := ReopenTicket(ticket, "continue", "", "", "copilot-chat", "", "", "", true, McpClientGeneric, "", ""); err == nil {
		t.Fatal("ReopenTicket() accepted an invalid status")
	}
	if ticket.Status != TicketStatus("paused") || len(ticket.Interactions) != beforeInteractions {
		t.Fatalf("invalid lifecycle mutated ticket: status=%q interactions=%d", ticket.Status, len(ticket.Interactions))
	}
}

func TestCreateTicketWritesOnlyManifest(t *testing.T) {
	root := t.TempDir()
	oldRoot := rootDir
	rootDir = root
	t.Cleanup(func() { rootDir = oldRoot })
	testSessionIDOverride = "lifecycle-create-session"
	t.Cleanup(func() { testSessionIDOverride = "" })
	ticket, err := CreateTicket("🎫️", "Manifest Only", "Prompt", "", "", "copilot-chat", "", true, "TEST/GOAL", "", true, "", McpClientGeneric, "", "")
	if err != nil {
		t.Fatalf("CreateTicket() failed: %v", err)
	}
	if got := ticketFolderEntries(t, ticket); len(got) != 1 || got[0] != filepath.Base(ticket.JsonPath) {
		t.Fatalf("created ticket folder = %v, want only %s", got, filepath.Base(ticket.JsonPath))
	}
}

func TestFinishAndReopenTicketCreateNoSideDocuments(t *testing.T) {
	ticket, root := setupLifecycleTicket(t, TicketStatusOpen)
	if err := os.WriteFile(filepath.Join(root, "changed.txt"), []byte("changed"), 0644); err != nil {
		t.Fatal(err)
	}
	if err := FinishTicket(ticket, "done", []string{"changed.txt"}, true, false); err != nil {
		t.Fatalf("FinishTicket() failed: %v", err)
	}
	if ticket.Status != TicketStatusClosed {
		t.Fatalf("status = %q, want closed", ticket.Status)
	}
	testSessionIDOverride = "lifecycle-reopen"
	t.Cleanup(func() { testSessionIDOverride = "" })
	if err := ReopenTicket(ticket, "continue", "", "", "copilot-chat", "", "", "", true, McpClientGeneric, "", ""); err != nil {
		t.Fatalf("ReopenTicket() failed: %v", err)
	}
	if ticket.Status != TicketStatusOpen {
		t.Fatalf("status = %q, want open", ticket.Status)
	}
	if got := ticketFolderEntries(t, ticket); len(got) != 1 || got[0] != filepath.Base(ticket.JsonPath) {
		t.Fatalf("ticket folder after close and reopen = %v, want only %s", got, filepath.Base(ticket.JsonPath))
	}
}

func TestFinishTicketKeepsAuthoredTicketDocuments(t *testing.T) {
	ticket, _ := setupLifecycleTicket(t, TicketStatusOpen)
	authored := filepath.Join(ticket.FolderPath, "notes", "📝️.md")
	if err := os.MkdirAll(filepath.Dir(authored), 0755); err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile(authored, []byte("keep"), 0644); err != nil {
		t.Fatal(err)
	}
	if err := FinishTicket(ticket, "done", []string{"changed.txt"}, true, true); err != nil {
		t.Fatalf("FinishTicket() failed: %v", err)
	}
	if data, err := os.ReadFile(authored); err != nil || string(data) != "keep" {
		t.Fatalf("authored ticket document = %q, %v; want kept", data, err)
	}
}

func TestTicketLifecycleSaveFailureRestoresTicket(t *testing.T) {
	t.Run("finish", func(t *testing.T) {
		ticket, _ := setupLifecycleTicket(t, TicketStatusOpen)
		beforeInteractions := len(ticket.Interactions)
		ticket.JsonPath = ticket.FolderPath
		if err := FinishTicket(ticket, "done", []string{"changed.txt"}, true, false); err == nil {
			t.Fatal("FinishTicket() succeeded with an unwritable manifest path")
		}
		if ticket.Status != TicketStatusOpen || len(ticket.Interactions) != beforeInteractions {
			t.Fatalf("failed close mutated ticket: status=%q interactions=%d", ticket.Status, len(ticket.Interactions))
		}
	})
	t.Run("reopen", func(t *testing.T) {
		ticket, _ := setupLifecycleTicket(t, TicketStatusClosed)
		beforeInteractions := len(ticket.Interactions)
		beforeSessions := len(ticket.Sessions)
		ticket.JsonPath = ticket.FolderPath
		testSessionIDOverride = "lifecycle-reopen-rollback"
		t.Cleanup(func() { testSessionIDOverride = "" })
		if err := ReopenTicket(ticket, "continue", "", "", "copilot-chat", "", "", "", true, McpClientGeneric, "", ""); err == nil {
			t.Fatal("ReopenTicket() succeeded with an unwritable manifest path")
		}
		if ticket.Status != TicketStatusClosed || len(ticket.Interactions) != beforeInteractions || len(ticket.Sessions) != beforeSessions {
			t.Fatalf("failed reopen mutated ticket: status=%q interactions=%d sessions=%d", ticket.Status, len(ticket.Interactions), len(ticket.Sessions))
		}
	})
}

func writeSparseTicketArtifact(t *testing.T, path string, size int64) {
	t.Helper()
	if err := os.MkdirAll(filepath.Dir(path), 0755); err != nil {
		t.Fatal(err)
	}
	f, err := os.Create(path)
	if err != nil {
		t.Fatal(err)
	}
	if err := f.Truncate(size); err != nil {
		_ = f.Close()
		t.Fatal(err)
	}
	if err := f.Close(); err != nil {
		t.Fatal(err)
	}
}

func TestFinishTicketPurgesOversizedArtifacts(t *testing.T) {
	tmpDir, ticketJSON := setupTicketDir(t)
	if output, err := exec.Command("git", "-C", tmpDir, "init", "-q").CombinedOutput(); err != nil {
		t.Fatalf("git init: %v\n%s", err, output)
	}
	oldRoot := rootDir
	rootDir = tmpDir
	defer func() { rootDir = oldRoot }()

	ticketDir := filepath.Dir(ticketJSON)
	now := time.Now().UTC()
	ticket := &Ticket{
		Year:       now.Year() % 100,
		Month:      int(now.Month()),
		Day:        now.Day(),
		Slug:       "TEST-TICKET",
		Title:      "Test Ticket",
		Status:     TicketStatusOpen,
		FolderPath: ticketDir,
		JsonPath:   ticketJSON,
		Interactions: []Interaction{{
			Kind: "ticket.open",
			Date: "2026-01-01 00:00:00",
		}},
	}

	const mib = 1024 * 1024
	writeSparseTicketArtifact(t, filepath.Join(ticketDir, "🗑️generated", "large.bin"), 5*mib+1)
	writeSparseTicketArtifact(t, filepath.Join(ticketDir, "🗑️generated", "exact-5mb.bin"), 5*mib)
	writeSparseTicketArtifact(t, filepath.Join(ticketDir, "🗑️generated", ".cache.bin"), 5*mib+1)
	writeSparseTicketArtifact(t, filepath.Join(ticketDir, "🗑️generated", "huge-dir", "blob.bin"), 10*mib+1)
	writeSparseTicketArtifact(t, filepath.Join(ticketDir, "🗑️generated", "small-dir", "small.bin"), 1*mib)
	writeSparseTicketArtifact(t, filepath.Join(ticketDir, "authored-large.bin"), 6*mib)
	old := time.Now().Add(-2 * time.Hour)
	for _, path := range []string{"🗑️generated/large.bin", "🗑️generated/exact-5mb.bin", "🗑️generated/.cache.bin", "🗑️generated/huge-dir/blob.bin", "🗑️generated/small-dir/small.bin"} {
		if err := os.Chtimes(filepath.Join(ticketDir, filepath.FromSlash(path)), old, old); err != nil {
			t.Fatal(err)
		}
	}

	testFile := "changed.txt"
	if err := os.WriteFile(filepath.Join(tmpDir, testFile), []byte("x"), 0644); err != nil {
		t.Fatal(err)
	}

	if err := FinishTicket(ticket, "Summary", []string{testFile}, true, false); err != nil {
		t.Fatalf("FinishTicket failed: %v", err)
	}
	if ticket.Status != TicketStatusClosed {
		t.Fatalf("ticket status = %v, want closed", ticket.Status)
	}

	assertNotExists := func(path string) {
		t.Helper()
		if _, err := os.Stat(path); !os.IsNotExist(err) {
			t.Fatalf("expected deleted: %s", path)
		}
	}
	assertExists := func(path string) {
		t.Helper()
		if _, err := os.Stat(path); err != nil {
			t.Fatalf("expected kept: %s (%v)", path, err)
		}
	}

	assertNotExists(filepath.Join(ticketDir, "🗑️generated", "large.bin"))
	assertNotExists(filepath.Join(ticketDir, "🗑️generated", ".cache.bin"))
	assertNotExists(filepath.Join(ticketDir, "🗑️generated", "huge-dir"))
	assertExists(filepath.Join(ticketDir, "🗑️generated", "exact-5mb.bin"))
	assertExists(filepath.Join(ticketDir, "🗑️generated", "small-dir", "small.bin"))
	assertExists(filepath.Join(ticketDir, "authored-large.bin"))
	assertExists(ticketJSON)
}
