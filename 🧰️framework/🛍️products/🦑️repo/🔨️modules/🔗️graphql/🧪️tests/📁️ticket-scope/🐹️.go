package graphql

import (
 "context"
 "encoding/json"
 "fmt"
 "os"
 "path/filepath"
 "reflect"
 "strings"
 "testing"
 "unicode/utf16"

 model "github.com/usalu/semio/repo/model"
 tickets "github.com/usalu/semio/repo/tickets"
 workspace "github.com/usalu/semio/repo/workspace"
 sandbox "github.com/usalu/semio/repo/workspace/sandbox"
)

type ticketReadProbe struct {
	tickets.TicketStore
	paths []string
}

func (store *ticketReadProbe) Read(path string) (string, error) {
	store.paths = append(store.paths, path)
	return store.TicketStore.Read(path)
}

// 🎯️TestDatedTicketReadsOnlyTheAddressedDocument verifies nullable lookup and document reads.
func TestDatedTicketReadsOnlyTheAddressedDocument(t *testing.T) {
	body, err := os.ReadFile(sandbox.OriginPath("..", "..", "🧪️tests", "🌿️tickets", "📁️scope", "dated-ticket.json"))
	if err != nil {
		t.Fatal(err)
	}
	var vectors struct {
		Date      [3]int
		Documents map[string]string
		Queries   []struct {
			Slug  string
			Day   int
			Title *string
			Reads []string
		}
	}
	if err := json.Unmarshal(body, &vectors); err != nil {
		t.Fatal(err)
	}
	y, m, d := vectors.Date[0], vectors.Date[1], vectors.Date[2]
	root := "/repo"
	repo := NewRepoContext(root).(*RepoContext)
	layout := repo.tickets.Layout
	memory := tickets.NewMemoryTicketStore()
	for slug, document := range vectors.Documents {
		memory.SeedFile(layout.DocumentPath(tickets.NewTicketID(y, m, d, slug)), document)
	}
	probe := &ticketReadProbe{TicketStore: memory}
	repo.tickets.Store = probe
	executor, err := NewExecutorWithContext(root, repo)
	if err != nil {
		t.Fatal(err)
	}
	for _, row := range vectors.Queries {
		t.Run(row.Slug, func(t *testing.T) {
			day := d
			if row.Day != 0 {
				day = row.Day
			}
			query := fmt.Sprintf(`{ ticket(year: %d, month: %d, day: %d, slug: %q) { title } }`, y, m, day, row.Slug)
			probe.paths = []string{}
			got, err := executor.Execute(context.Background(), query, nil)
			if err != nil {
				t.Fatal(err)
			}
			var value any
			if row.Title != nil {
				value = map[string]any{"title": *row.Title}
			}
			expected := map[string]any{"ticket": value}
			if !reflect.DeepEqual(got, expected) {
				t.Fatalf("got %#v, want %#v", got, expected)
			}
			paths := make([]string, 0, len(row.Reads))
			for _, slug := range row.Reads {
				paths = append(paths, layout.DocumentPath(tickets.NewTicketID(y, m, d, slug)))
			}
			if !reflect.DeepEqual(probe.paths, paths) {
				t.Fatalf("reads %v, want %v", probe.paths, paths)
			}
			rows, err := repo.GetTickets(&y, &m, &day, nil)
			if err != nil {
				t.Fatal(err)
			}
			var reference any
			for _, ticket := range rows {
				if ticket.Slug == row.Slug {
					reference = map[string]any{"title": ticket.Title}
				}
			}
			if !reflect.DeepEqual(value, reference) {
				t.Fatalf("list reference returned %#v, want %#v", reference, value)
			}
		})
	}
	incomplete, err := executor.Execute(context.Background(), `{ ticket(year: 26, month: 2, slug: "OTHER") { title } }`, nil)
	if err != nil || !reflect.DeepEqual(incomplete, map[string]any{"ticket": map[string]any{"title": "Sibling ticket"}}) {
		t.Fatalf("partial date: got %#v, error=%v", incomplete, err)
	}
}

type ticketScopeVectors struct {
 Clock struct {Year,Month,Day int;Stamp string}
 Roots []struct {Name,Draft string}
 Open model.TicketOpenInput
 Change struct {Title,Description,LLM,Effort,Client string;NoManagement bool}
 Close struct {Summary string;Files []string;NoManagement bool}
 Reopen model.TicketReopenInput
 Expected struct {Slug,Status,Prompt,OriginalSlug,OtherStatus,OtherPrompt string;Kinds,OtherKinds,DraftFiles []string}
}

// 🧭️TestTicketContextsKeepIndependentLifecycles exercises actual rooted GraphQL mutations.
func TestTicketContextsKeepIndependentLifecycles(t *testing.T) {
 data,err:=os.ReadFile(sandbox.OriginPath("..","..","🧪️tests","🌿️tickets","📁️scope","🔣️.json"));if err!=nil {t.Fatal(err)}
 var vectors ticketScopeVectors;if err=json.Unmarshal(data,&vectors);err!=nil {t.Fatal(err)}
 parent:=os.Getenv("SEMIO_TEST_ARTIFACT_DIR")
 if !filepath.IsAbs(parent)||len(utf16.Encode([]rune(filepath.Join(parent,"tkt-"+strings.Repeat("x",32),"a/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️10/☀️21/RENAMED-TICKET/📌️important/📝️.md"))))>256 {t.Fatal("bounded owned ticket artifact directory required")}
 base,err:=os.MkdirTemp(parent,"tkt-");if err!=nil {t.Fatal(err)};defer os.RemoveAll(base)
 ambient:=workspace.GetRootDir();cwd,err:=os.Stat(".");if err!=nil {t.Fatal(err)}
 contexts:=make([]*RepoContext,len(vectors.Roots));opened:=make([]*model.Ticket,len(vectors.Roots))
 for i,root:=range vectors.Roots {
  path:=filepath.Join(base,root.Name);if err=os.MkdirAll(filepath.Join(path,".🧬semio","🦑️repo","📝️drafts","seed"),0755);err!=nil {t.Fatal(err)}
  if err=os.WriteFile(filepath.Join(path,".🧬semio","🦑️repo","📝️drafts","seed","note.md"),[]byte(root.Draft),0644);err!=nil {t.Fatal(err)}
  contexts[i]=NewRepoContext(path).(*RepoContext);contexts[i].tickets.Clock=tickets.NewFixedTicketClock(vectors.Clock.Year,vectors.Clock.Month,vectors.Clock.Day,vectors.Clock.Stamp);contexts[i].tickets.Events=tickets.NewRecordingEventSink()
 }
 for i,c:=range contexts {opened[i],err=c.TicketOpen(vectors.Open);if err!=nil {t.Fatal(err)}}
 otherBefore,err:=os.ReadFile(opened[1].JsonPath);if err!=nil {t.Fatal(err)}
 first:=opened[0];change:=vectors.Change
 changed,err:=contexts[0].TicketChange(model.TicketChangeInput{Year:first.Year,Month:first.Month,Day:first.Day,Slug:first.Slug,Title:&change.Title,Prompt:&change.Description,LLM:&change.LLM,Effort:&change.Effort,Client:&change.Client,NoManagement:true});if err!=nil {t.Fatal(err)}
 if changed.Slug!=vectors.Expected.Slug||changed.Description!=vectors.Expected.Prompt {t.Fatalf("changed=%+v",changed)}
 badClient,badTitle:="not-a-client","Forbidden Rename";before,err:=os.ReadFile(changed.JsonPath);if err!=nil {t.Fatal(err)}
 if _,err=contexts[0].TicketChange(model.TicketChangeInput{Year:changed.Year,Month:changed.Month,Day:changed.Day,Slug:changed.Slug,Title:&badTitle,Client:&badClient,NoManagement:true});err==nil {t.Fatal("invalid client accepted")}
 after,err:=os.ReadFile(changed.JsonPath);if err!=nil||!reflect.DeepEqual(before,after) {t.Fatalf("invalid request changed original: %v",err)}
 closed,err:=contexts[0].TicketClose(model.TicketCloseInput{Year:changed.Year,Month:changed.Month,Day:changed.Day,Slug:changed.Slug,Summary:vectors.Close.Summary,Files:vectors.Close.Files,NoManagement:true});if err!=nil {t.Fatal(err)}
 again:=filepath.Join(base,"a",".🧬semio","🦑️repo","📝️drafts","again");if err=os.MkdirAll(again,0755);err!=nil {t.Fatal(err)}
 if err=os.WriteFile(filepath.Join(again,"note.md"),[]byte("second\n"),0644);err!=nil {t.Fatal(err)}
 reopen:=vectors.Reopen;reopen.Year=closed.Year;reopen.Month=closed.Month;reopen.Day=closed.Day;reopen.Slug=closed.Slug
 reopened,err:=contexts[0].TicketReopen(reopen);if err!=nil {t.Fatal(err)}
 kinds:=make([]string,0,len(reopened.Interactions));for _,interaction:=range reopened.Interactions {kinds=append(kinds,interaction.Kind)}
 if string(reopened.Status)!=vectors.Expected.Status||!reflect.DeepEqual(kinds,vectors.Expected.Kinds) {t.Fatalf("reopened=%+v kinds=%v",reopened,kinds)}
 for i,name:=range vectors.Expected.DraftFiles {body,err:=os.ReadFile(filepath.Join(reopened.FolderPath,name));if err!=nil {t.Fatal(err)};want:=vectors.Roots[0].Draft;if i==1 {want="second\n"};if string(body)!=want {t.Fatalf("draft %s=%q",name,body)}}
 otherAfter,err:=os.ReadFile(opened[1].JsonPath);if err!=nil||!reflect.DeepEqual(otherBefore,otherAfter) {t.Fatalf("sibling changed: %v",err)}
 if ok,err:=contexts[0].TicketDelete(model.TicketDeleteInput{Year:reopened.Year,Month:reopened.Month,Day:reopened.Day,Slug:reopened.Slug,NoManagement:true});err!=nil||!ok {t.Fatalf("delete=%v %v",ok,err)}
 if _,err=os.Stat(reopened.FolderPath);!os.IsNotExist(err) {t.Fatalf("deleted ticket remains: %v",err)}
 if _,err=os.Stat(opened[1].JsonPath);err!=nil {t.Fatal(err)}
 current,err:=os.Stat(".");if err!=nil||!os.SameFile(cwd,current)||workspace.GetRootDir()!=ambient {t.Fatal("repository context changed ambient root/cwd")}
}
