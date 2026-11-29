// 🧹️ The purge-generated law: real files in a throwaway git repository outside the checkout reproduce the plan that the independent Python model froze for every case, a dry run changes nothing, and an apply removes exactly the planned paths.
// @see ../🧫️fixtures/🧹️purge-generated/🧹️cases.json
// @see ./🐍️.py

package tickets

import (
	bytes "bytes"
	sha256 "crypto/sha256"
	hex "encoding/hex"
	json "encoding/json"
	fmt "fmt"
	fs "io/fs"
	os "os"
	filepath "path/filepath"
	reflect "reflect"
	sort "sort"
	strings "strings"
	testing "testing"
	time "time"

	workspace "github.com/usalu/semio/repo/workspace"
	sandbox "github.com/usalu/semio/repo/workspace/sandbox"
)

type purgeEntry struct {
	Path       string `json:"path"`
	Kind       string `json:"kind"`
	Bytes      int64  `json:"bytes"`
	AgeSeconds int64  `json:"ageSeconds"`
	Tracked    bool   `json:"tracked"`
	Target     string `json:"target"`
}

type purgeTicket struct {
	ID       string       `json:"id"`
	Manifest string       `json:"manifest"`
	Entries  []purgeEntry `json:"entries"`
}

type purgeRequest struct {
	Scope     string `json:"scope"`
	Ticket    string `json:"ticket"`
	Selection string `json:"selection"`
}

type purgeCase struct {
	ID      string        `json:"id"`
	Git     bool          `json:"git"`
	Request purgeRequest  `json:"request"`
	Tickets []purgeTicket `json:"tickets"`
	Expect  PurgePlan     `json:"expect"`
}

type purgeFixture struct {
	Policy struct {
		GeneratedDirectory   string `json:"generatedDirectory"`
		OversizedFileBytes   int64  `json:"oversizedFileBytes"`
		OversizedFolderBytes int64  `json:"oversizedFolderBytes"`
		LiveWriterSeconds    int64  `json:"liveWriterSeconds"`
	} `json:"policy"`
	Cases []purgeCase `json:"cases"`
}

type purgeWorld struct {
	root, ticketsDir, external string
}

func loadPurgeFixture(t *testing.T) purgeFixture {
	t.Helper()
	data, err := os.ReadFile(sandbox.OriginPath("..", "..", "🧪️tests", "🧫️fixtures", "🧹️purge-generated", "🧹️cases.json"))
	if err != nil {
		t.Fatal(err)
	}
	var fixture purgeFixture
	if err := json.Unmarshal(data, &fixture); err != nil {
		t.Fatal(err)
	}
	return fixture
}

func purgeGit(t *testing.T, root string, stdin []byte, args ...string) {
	t.Helper()
	command := workspace.ToolCommand("git", append([]string{"-C", root}, args...)...)
	command.Env = gitQueryEnvironment(command.Env, root)
	command.Stdin = bytes.NewReader(stdin)
	if output, err := command.CombinedOutput(); err != nil {
		t.Fatalf("git %v: %v\n%s", args, err, output)
	}
}

func materializePurgeCase(t *testing.T, scratch string, c purgeCase, now time.Time) purgeWorld {
	t.Helper()
	root, err := os.MkdirTemp(scratch, "repo-")
	if err != nil {
		t.Fatal(err)
	}
	external, err := os.MkdirTemp(scratch, "external-")
	if err != nil {
		t.Fatal(err)
	}
	writePurgeFile(t, filepath.Join(external, "blob.bin"), 11<<20, now.Add(-24*time.Hour))
	if c.Git {
		purgeGit(t, root, nil, "init", "-q")
	}
	world := purgeWorld{root: root, ticketsDir: filepath.Join(root, ".🧬semio", "🦑️repo", "🎫️tickets"), external: external}
	var tracked []string
	for _, ticket := range c.Tickets {
		dir := filepath.Join(world.ticketsDir, filepath.FromSlash(ticket.ID))
		if err := os.MkdirAll(dir, 0o755); err != nil {
			t.Fatal(err)
		}
		manifests := map[string]string{"open": `{"status":"open"}`, "closed": `{"status":"closed"}`, "closing": `{"status":"closing"}`, "invalid": `{`}
		if text, found := manifests[ticket.Manifest]; found {
			if err := os.WriteFile(filepath.Join(dir, "🎫️ticket.json"), []byte(text), 0o644); err != nil {
				t.Fatal(err)
			}
		}
		for _, entry := range ticket.Entries {
			path := filepath.Join(dir, filepath.FromSlash(entry.Path))
			if err := os.MkdirAll(filepath.Dir(path), 0o755); err != nil {
				t.Fatal(err)
			}
			switch entry.Kind {
			case "directory":
				if err := os.MkdirAll(path, 0o755); err != nil {
					t.Fatal(err)
				}
			case "symlink":
				if err := os.Symlink(filepath.Join(external, filepath.FromSlash(strings.TrimPrefix(entry.Target, "external"))), path); err != nil {
					t.Skipf("platform does not permit symbolic links: %v", err)
				}
			default:
				writePurgeFile(t, path, entry.Bytes, now.Add(-time.Duration(entry.AgeSeconds)*time.Second))
				if entry.Tracked {
					tracked = append(tracked, filepath.ToSlash(mustRelative(root, path)))
				}
			}
		}
	}
	if len(tracked) > 0 {
		purgeGit(t, root, []byte(strings.Join(tracked, "\x00")), "add", "-f", "--pathspec-from-file=-", "--pathspec-file-nul")
	}
	return world
}

func writePurgeFile(t *testing.T, path string, size int64, modified time.Time) {
	t.Helper()
	if err := os.MkdirAll(filepath.Dir(path), 0o755); err != nil {
		t.Fatal(err)
	}
	file, err := os.Create(path)
	if err != nil {
		t.Fatal(err)
	}
	if err := file.Truncate(size); err != nil {
		t.Fatal(err)
	}
	if err := file.Close(); err != nil {
		t.Fatal(err)
	}
	if err := os.Chtimes(path, modified, modified); err != nil {
		t.Fatal(err)
	}
}

func purgeTree(t *testing.T, root string) map[string]string {
	t.Helper()
	tree := map[string]string{}
	err := filepath.WalkDir(root, func(path string, entry fs.DirEntry, walkErr error) error {
		if walkErr != nil {
			return walkErr
		}
		relative := filepath.ToSlash(mustRelative(root, path))
		if relative == ".git" || strings.HasPrefix(relative, ".git/") {
			if entry.IsDir() {
				return filepath.SkipDir
			}
			return nil
		}
		info, err := entry.Info()
		if err != nil {
			return err
		}
		size := int64(0)
		if info.Mode().IsRegular() {
			size = info.Size()
		}
		tree[relative] = fmt.Sprintf("%s|%d|%s", info.Mode().Type(), size, info.ModTime().UTC().Format(time.RFC3339Nano))
		return nil
	})
	if err != nil {
		t.Fatal(err)
	}
	return tree
}

func purgeRequestOptions(c purgeCase, world purgeWorld, now time.Time, apply bool) PurgeOptions {
	return PurgeOptions{Root: world.root, TicketsDir: world.ticketsDir, Selection: PurgeSelection(c.Request.Selection), Apply: apply, Now: now}
}

func runPurgeCase(c purgeCase, world purgeWorld, now time.Time, apply bool) (PurgePlan, error) {
	options := purgeRequestOptions(c, world, now, apply)
	if c.Request.Scope == "ticket" {
		return PurgeTicketGeneratedOutput(options, []string{filepath.Join(world.ticketsDir, filepath.FromSlash(c.Request.Ticket))})
	}
	return PurgeClosedTicketGeneratedOutput(options)
}

func normalizePurgePlan(plan PurgePlan) PurgePlan {
	if plan.Removals == nil {
		plan.Removals = []PurgeRemoval{}
	}
	if plan.Skips == nil {
		plan.Skips = []PurgeSkip{}
	}
	return plan
}

func TestPurgePolicyMatchesTheSchemaFixture(t *testing.T) {
	fixture := loadPurgeFixture(t)
	if fixture.Policy.GeneratedDirectory != TicketGeneratedDirectory || fixture.Policy.OversizedFileBytes != OversizedFileBytes || fixture.Policy.OversizedFolderBytes != OversizedFolderBytes || time.Duration(fixture.Policy.LiveWriterSeconds)*time.Second != LiveWriterWindow {
		t.Fatalf("purge policy differs from the frozen fixture policy: %+v", fixture.Policy)
	}
	if len(fixture.Cases) == 0 {
		t.Fatal("no purge cases")
	}
}

func TestPurgeReproducesEveryFrozenPlanFromRealFiles(t *testing.T) {
	fixture := loadPurgeFixture(t)
	scratch, err := os.MkdirTemp("", "purge-generated-")
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { _ = os.RemoveAll(scratch) })
	now := time.Now().Truncate(time.Second)
	for _, c := range fixture.Cases {
		t.Run(c.ID, func(t *testing.T) {
			world := materializePurgeCase(t, scratch, c, now)
			before := purgeTree(t, world.root)
			externalBefore := purgeTree(t, world.external)
			want := normalizePurgePlan(c.Expect)
			dry, err := runPurgeCase(c, world, now, false)
			if err != nil {
				t.Fatal(err)
			}
			if got := normalizePurgePlan(dry); !reflect.DeepEqual(got, want) {
				t.Fatalf("dry-run plan differs\n got: %+v\nwant: %+v", got, want)
			}
			if after := purgeTree(t, world.root); !reflect.DeepEqual(after, before) {
				t.Fatalf("a dry run changed the repository")
			}
			applied, err := runPurgeCase(c, world, now, true)
			if err != nil {
				t.Fatal(err)
			}
			if got := normalizePurgePlan(applied); !reflect.DeepEqual(got, want) {
				t.Fatalf("applied plan differs\n got: %+v\nwant: %+v", got, want)
			}
			remaining := map[string]string{}
			for path, state := range before {
				remaining[path] = state
			}
			for _, removal := range want.Removals {
				prefix := filepath.ToSlash(mustRelative(world.root, filepath.Join(world.ticketsDir, filepath.FromSlash(removal.Path))))
				for path := range remaining {
					if path == prefix || strings.HasPrefix(path, prefix+"/") {
						delete(remaining, path)
					}
				}
			}
			after := purgeTree(t, world.root)
			var missing, extra []string
			for path := range remaining {
				if _, found := after[path]; !found {
					missing = append(missing, path)
				}
			}
			for path := range after {
				if _, found := remaining[path]; !found {
					extra = append(extra, path)
				}
			}
			sort.Strings(missing)
			sort.Strings(extra)
			if len(missing) > 0 || len(extra) > 0 {
				t.Fatalf("apply removed or kept the wrong paths\n vanished: %v\n survived: %v", missing, extra)
			}
			if !reflect.DeepEqual(purgeTree(t, world.external), externalBefore) {
				t.Fatalf("a purge reached through a link into the external folder")
			}
		})
	}
}

func TestPurgeNeverAppliesWithoutAnExplicitApply(t *testing.T) {
	fixture := loadPurgeFixture(t)
	scratch, err := os.MkdirTemp("", "purge-default-")
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { _ = os.RemoveAll(scratch) })
	c := fixture.Cases[2]
	now := time.Now().Truncate(time.Second)
	world := materializePurgeCase(t, scratch, c, now)
	before := purgeTree(t, world.root)
	if _, err := PurgeClosedTicketGeneratedOutput(PurgeOptions{Root: world.root, TicketsDir: world.ticketsDir, Now: now}); err != nil {
		t.Fatal(err)
	}
	if !reflect.DeepEqual(purgeTree(t, world.root), before) {
		t.Fatal("the default purge changed the repository")
	}
}

func TestPurgeLeavesAMissingTicketsFolderAlone(t *testing.T) {
	plan, err := PurgeClosedTicketGeneratedOutput(PurgeOptions{Root: t.TempDir(), TicketsDir: filepath.Join(t.TempDir(), "absent"), Apply: true})
	if err != nil || len(plan.Removals) != 0 || len(plan.Skips) != 0 {
		t.Fatalf("plan %+v err %v", plan, err)
	}
}

func TestPurgeLeavesATicketWithALiveRegisteredWriterAlone(t *testing.T) {
	fixture := loadPurgeFixture(t)
	scratch, err := os.MkdirTemp("", "purge-writers-")
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { _ = os.RemoveAll(scratch) })
	c := fixture.Cases[2]
	now := time.Now().Truncate(time.Second)
	world := materializePurgeCase(t, scratch, c, now)
	dry, err := PurgeClosedTicketGeneratedOutput(PurgeOptions{Root: world.root, TicketsDir: world.ticketsDir, Now: now})
	if err != nil {
		t.Fatal(err)
	}
	if len(dry.Removals) == 0 {
		t.Fatal("the fixture case has nothing to purge")
	}
	before := purgeTree(t, world.root)
	live := func(string, string) []int { return []int{4242} }
	held, err := PurgeClosedTicketGeneratedOutput(PurgeOptions{Root: world.root, TicketsDir: world.ticketsDir, Now: now, Apply: true, Writers: live})
	if err != nil {
		t.Fatal(err)
	}
	reasons := map[string]int{}
	for _, skip := range held.Skips {
		reasons[skip.Reason]++
	}
	if len(held.Removals) != 0 || reasons["writers-live"] == 0 || !reflect.DeepEqual(purgeTree(t, world.root), before) {
		t.Fatalf("a ticket with a live registered writer was purged: %v %v", held.Removals, reasons)
	}
	none := func(string, string) []int { return nil }
	done, err := PurgeClosedTicketGeneratedOutput(PurgeOptions{Root: world.root, TicketsDir: world.ticketsDir, Now: now, Apply: true, Writers: none})
	if err != nil {
		t.Fatal(err)
	}
	if !reflect.DeepEqual(normalizePurgePlan(done), normalizePurgePlan(dry)) {
		t.Fatalf("without writers the purge must equal the dry plan: %v != %v", done, dry)
	}
}

func TestLiveTicketWritersReadsTheRegistryTheDriversWrite(t *testing.T) {
	root := t.TempDir()
	ticketDir := filepath.Join(root, ".🧬semio", "🦑️repo", "🎫️tickets", "🎆️26", "🌙️11", "☀️28", "DRIVER-RUN")
	sum := sha256.Sum256([]byte(filepath.ToSlash(mustRelative(root, ticketDir))))
	folder := filepath.Join(root, ".cache", "f", "ticket-writers", hex.EncodeToString(sum[:])[:24])
	if err := os.MkdirAll(folder, 0o755); err != nil {
		t.Fatal(err)
	}
	write := func(name, body string) {
		if err := os.WriteFile(filepath.Join(folder, name), []byte(body), 0o644); err != nil {
			t.Fatal(err)
		}
	}
	if got := LiveTicketWriters(root, ticketDir); len(got) != 0 {
		t.Fatalf("an empty registry has no writers: %v", got)
	}
	write(fmt.Sprintf("%d-1.json", os.Getpid()), fmt.Sprintf(`{"version":1,"pid":%d,"startMs":1}`, os.Getpid()))
	write("2147483646-1.json", `{"version":1,"pid":2147483646,"startMs":1}`)
	write("damaged.json", "{")
	write("foreign.json", fmt.Sprintf(`{"version":2,"pid":%d}`, os.Getpid()))
	if got := LiveTicketWriters(root, ticketDir); !reflect.DeepEqual(got, []int{os.Getpid()}) {
		t.Fatalf("only the live pid of a valid record counts: %v", got)
	}
}

func TestPurgeOfTheClosingTicketTakesRecentOutputButNeverWhatARegisteredWriterHolds(t *testing.T) {
	fixture := loadPurgeFixture(t)
	scratch, err := os.MkdirTemp("", "purge-closing-")
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { _ = os.RemoveAll(scratch) })
	var c purgeCase
	for _, candidate := range fixture.Cases {
		if candidate.ID == "live-writer-window-boundary" {
			c = candidate
		}
	}
	if c.ID == "" {
		t.Fatal("the fixture case with a file written just now is missing")
	}
	now := time.Now().Truncate(time.Second)
	world := materializePurgeCase(t, scratch, c, now)
	ticketDir := filepath.Join(world.ticketsDir, filepath.FromSlash(c.Tickets[0].ID))
	closing := func(writers func(string, string) []int) PurgeOptions {
		return PurgeOptions{Root: world.root, TicketsDir: world.ticketsDir, Selection: PurgeGenerated, Apply: true, Closing: true, Now: now, Writers: writers}
	}
	none := func(string, string) []int { return nil }
	live := func(string, string) []int { return []int{4242} }
	waiting, err := PurgeTicketGeneratedOutput(PurgeOptions{Root: world.root, TicketsDir: world.ticketsDir, Selection: PurgeGenerated, Apply: true, Now: now, Writers: none}, []string{ticketDir})
	if err != nil || len(waiting.Removals) != 0 || len(waiting.Skips) != 1 || waiting.Skips[0].Reason != "live-writer" {
		t.Fatalf("outside the close a file written just now keeps the folder: %+v %v", waiting, err)
	}
	before := purgeTree(t, world.root)
	held, err := PurgeTicketGeneratedOutput(closing(live), []string{ticketDir})
	if err != nil || len(held.Removals) != 0 || len(held.Skips) != 1 || held.Skips[0].Reason != "writers-live" || !reflect.DeepEqual(purgeTree(t, world.root), before) {
		t.Fatalf("the close must not take a folder a registered writer holds: %+v %v", held, err)
	}
	done, err := PurgeTicketGeneratedOutput(closing(none), []string{ticketDir})
	if err != nil || len(done.Skips) != 0 || len(done.Removals) == 0 {
		t.Fatalf("the close takes the whole generated folder: %+v %v", done, err)
	}
	if _, err := os.Lstat(filepath.Join(ticketDir, TicketGeneratedDirectory)); err != nil && !os.IsNotExist(err) {
		t.Fatal(err)
	} else if err == nil {
		t.Fatalf("the generated folder survived the close of its ticket")
	}
}
