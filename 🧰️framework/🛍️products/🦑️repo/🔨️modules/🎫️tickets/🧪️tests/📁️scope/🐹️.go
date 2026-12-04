package tickets

import (
 "encoding/json"
 "os"
 "path/filepath"
 "reflect"
 "sort"
 "strings"
 model "github.com/usalu/semio/repo/model"
 "testing"
 "unicode/utf16"

 sandbox "github.com/usalu/semio/repo/workspace/sandbox"
)

type chronologicalReadProbe struct {
	TicketStore
	paths []string
 directories []string
}

func (store *chronologicalReadProbe) Read(path string) (string, error) {
	store.paths = append(store.paths, path)
	return store.TicketStore.Read(path)
}

func (store *chronologicalReadProbe) Entries(path string) ([]DirectoryEntry, error) {
 store.directories = append(store.directories, path)
 return store.TicketStore.Entries(path)
}

// 🕰️TestNewestTicketVisitsDatesInReverse checks the shared chronology and read footprint.
func TestNewestTicketVisitsDatesInReverse(t *testing.T) {
	body, err := os.ReadFile(sandbox.OriginPath("..", "..", "..", "🎫️tickets", "🧪️tests", "🧫️fixtures", "newest-ticket.json"))
	if err != nil {
		t.Fatal(err)
	}
	var vectors struct {
		Rows []struct {
			ID, Title string
			Invalid   bool
		}
		Queries []struct {
			Slug  string
			Title *string
		}
		Latest string
	}
	if err := json.Unmarshal(body, &vectors); err != nil {
		t.Fatal(err)
	}
	layout := NewTicketLayout("/repo/meta")
	memory := NewMemoryTicketStore()
	probe := &chronologicalReadProbe{TicketStore: memory}
	service := NewTicketService(layout, probe, NullIssueTracker{}, NewFixedTicketClock(26, 2, 4, ""), NewRecordingEventSink())
	for _, row := range vectors.Rows {
		id, err := ParseTicketID(row.ID)
		if err != nil {
			t.Fatal(err)
		}
		raw, err := json.Marshal(map[string]string{"title": row.Title, "status": "open"})
		if err != nil {
			t.Fatal(err)
		}
		if row.Invalid {
			raw = []byte("{")
		}
		memory.SeedFile(layout.DocumentPath(id), string(raw))
	}
	reference, err := service.List(nil, nil, nil)
	if err != nil {
		t.Fatal(err)
	}
	for _, row := range vectors.Queries {
		t.Run(row.Slug, func(t *testing.T) {
			probe.paths = nil
			got, err := service.FindBySlug(row.Slug)
			if row.Title == nil {
				if err == nil || got != nil || len(probe.paths) != 0 {
					t.Fatalf("got ticket=%v, error=%v, reads=%v", got, err, probe.paths)
				}
				return
			}
			if err != nil || got.Title != *row.Title {
				t.Fatalf("got ticket=%v, error=%v, want %q", got, err, *row.Title)
			}
			var reads []string
			for index := len(vectors.Rows) - 1; index >= 0; index-- {
				candidate := vectors.Rows[index]
				id, err := ParseTicketID(candidate.ID)
				if err != nil {
					t.Fatal(err)
				}
				if id.Slug != row.Slug && BaseName(id.Slug) != row.Slug {
					continue
				}
				reads = append(reads, layout.DocumentPath(id))
				if !candidate.Invalid {
					break
				}
			}
			if !reflect.DeepEqual(probe.paths, reads) {
				t.Fatalf("reads %v, want %v", probe.paths, reads)
			}
			for index := len(reference) - 1; index >= 0; index-- {
				ticket := reference[index]
				if ticket.Slug == row.Slug || BaseName(ticket.Slug) == row.Slug {
					if ticket.Title != got.Title {
						t.Fatalf("list reference returned %q", ticket.Title)
					}
					return
				}
			}
			t.Fatal("list reference omitted the match")
		})
	}
	probe.paths = nil
	latest, err := service.Latest()
	if err != nil || latest.Title != vectors.Latest {
		t.Fatalf("got ticket=%v, error=%v", latest, err)
	}
	order := append(vectors.Rows[:0:0], vectors.Rows...)
	sort.Slice(order, func(a, b int) bool { return order[a].ID > order[b].ID })
	var reads []string
	for _, row := range order {
		id, err := ParseTicketID(row.ID)
		if err != nil {
			t.Fatal(err)
		}
		reads = append(reads, layout.DocumentPath(id))
		if !row.Invalid {
			break
		}
	}
	if !reflect.DeepEqual(probe.paths, reads) {
		t.Fatalf("reads %v, want %v", probe.paths, reads)
	}
}

// 🛡️TestTicketScopePortableSegments shares the language-neutral path vocabulary.
func TestTicketScopePortableSegments(t *testing.T) {
 data,err:=os.ReadFile(sandbox.OriginPath("..","..","..","🔗️graphql","🧪️tests","🌿️tickets","📁️scope","🔣️.json"));if err!=nil {t.Fatal(err)}
 var vectors struct {InvalidSegments,ValidSegments []string};if err=json.Unmarshal(data,&vectors);err!=nil {t.Fatal(err)}
 for _,value:=range vectors.InvalidSegments {if portableDraftSegment(value) {t.Errorf("invalid segment accepted: %q",value)}}
 for _,value:=range vectors.ValidSegments {if !portableDraftSegment(value) {t.Errorf("valid segment refused: %q",value)}}
}

// 🧭️TestTicketScopeInvalidIDsHaveNoEffects refuses escaped paths before a store effect.
func TestTicketScopeInvalidIDsHaveNoEffects(t *testing.T) {
 store:=NewMemoryTicketStore();store.SeedFile("/repo/outside.txt","keep")
 service:=NewTicketService(NewTicketLayout("/repo/.🧬semio/🦑️repo"),store,NullIssueTracker{},NewFixedTicketClock(26,10,21,"2026-10-21 00:00:00"),NewRecordingEventSink())
 before:=store.Snapshot()
 for _,slug:=range []string{"","..","a/../b","a//b","a\\b","CON"} {
  if err:=service.Delete(NewTicketID(26,10,21,slug),true);err==nil {t.Errorf("invalid delete accepted: %q",slug)}
  if !reflect.DeepEqual(before,store.Snapshot()) {t.Fatal("invalid identity changed the store")}
 }
}

// 🔗️TestTicketScopeDraftSymlinksHaveNoEffects exercises genuine store metadata.
func TestTicketScopeDraftSymlinksHaveNoEffects(t *testing.T) {
 store:=NewMemoryTicketStore();root:="/repo/.🧬semio/🦑️repo";store.SeedDirectory(JoinPath(root,"📝️drafts/seed"));store.SeedSymlink(JoinPath(root,"📝️drafts/seed/link"))
 service:=NewTicketService(NewTicketLayout(root),store,NullIssueTracker{},NewFixedTicketClock(26,10,21,"2026-10-21 00:00:00"),NewRecordingEventSink())
 before:=store.Snapshot();paths:=store.Paths()
 _,err:=service.Open(TicketOpenRequest{Emoji:"🎫️",Title:"Scoped Ticket",Prompt:"Prompt",Client:"codex",Goal:"SCOPED",Draft:"seed",NoManagement:true})
 if err==nil {t.Fatal("symlink draft accepted")}
 if !reflect.DeepEqual(before,store.Snapshot())||!reflect.DeepEqual(paths,store.Paths()) {t.Fatal("draft preflight changed the store")}
}

// 📏️ticketScopeLongComponent reads the shared projected-path counterexample.
func ticketScopeLongComponent(t *testing.T) string {
 t.Helper();data,err:=os.ReadFile(sandbox.OriginPath("..","..","..","🔗️graphql","🧪️tests","🌿️tickets","📁️scope","🔣️.json"));if err!=nil {t.Fatal(err)}
 var vectors struct{ProjectedPathSegment string};if err=json.Unmarshal(data,&vectors);err!=nil {t.Fatal(err)};if vectors.ProjectedPathSegment=="" {t.Fatal("shared projected path vector required")};return vectors.ProjectedPathSegment
}

// 📦️TestTicketScopeProjectedDraftRefusesBeforeCreate checks every moved descendant.
func TestTicketScopeProjectedDraftRefusesBeforeCreate(t *testing.T) {
 store:=NewMemoryTicketStore();layout:=NewTicketLayout("/r/m");component:=ticketScopeLongComponent(t)
 source:=JoinPath(JoinPath(layout.RepoMetaDir(),"📝️drafts/seed/tree"),component);store.SeedFile(source,"keep")
 destination:=JoinPath(JoinPath(layout.TicketDir(NewTicketID(26,10,21,"SCOPED-TICKET")),"tree"),component)
 if len(utf16.Encode([]rune(source)))>256||len(utf16.Encode([]rune(destination)))<=256 {t.Fatal("projected extent fixture is not discriminating")}
 service:=NewTicketService(layout,store,NullIssueTracker{},NewFixedTicketClock(26,10,21,"2026-10-21 00:00:00"),NewRecordingEventSink())
 before,paths:=store.Snapshot(),store.Paths()
 if _,err:=service.Open(TicketOpenRequest{Emoji:"🎫️",Title:"Scoped Ticket",Prompt:"Prompt",Client:"codex",Goal:"SCOPED",Draft:"seed",NoManagement:true});err==nil {t.Fatal("projected overflow accepted")}
 if !reflect.DeepEqual(before,store.Snapshot())||!reflect.DeepEqual(paths,store.Paths()) {t.Fatal("projected refusal changed the store")}
}

// 🌳️TestTicketScopeProjectedRetitleRefusesBeforeRename keeps the existing tree intact.
func TestTicketScopeProjectedRetitleRefusesBeforeRename(t *testing.T) {
 store:=NewMemoryTicketStore();layout:=NewTicketLayout("/r/m");service:=NewTicketService(layout,store,NullIssueTracker{},NewFixedTicketClock(26,10,21,"2026-10-21 00:00:00"),NewRecordingEventSink())
 opened,err:=service.Open(TicketOpenRequest{Emoji:"🎫️",Title:"Short",Prompt:"Prompt",Client:"codex",Goal:"SCOPED",NoManagement:true});if err!=nil {t.Fatal(err)}
 id,err:=ParseTicketID(opened.ID);if err!=nil {t.Fatal(err)};component:=ticketScopeLongComponent(t)
 source:=JoinPath(JoinPath(layout.TicketDir(id),"tree"),component);store.SeedFile(source,"keep")
 next:=NewTicketID(26,10,21,"A-LONGER-RENAMED-TICKET");destination:=JoinPath(JoinPath(layout.TicketDir(next),"tree"),component)
 if len(utf16.Encode([]rune(source)))>256||len(utf16.Encode([]rune(destination)))<=256||len(utf16.Encode([]rune(layout.ImportantPath(next))))>256 {t.Fatal("retitle extent fixture is not discriminating")}
 before,paths:=store.Snapshot(),store.Paths();title:="A Longer Renamed Ticket"
 if _,err=service.Change(TicketChangeRequest{ID:opened.ID,Title:&title,NoManagement:true});err==nil {t.Fatal("projected retitle overflow accepted")}
 if !reflect.DeepEqual(before,store.Snapshot())||!reflect.DeepEqual(paths,store.Paths()) {t.Fatal("retitle refusal changed the store")}
}

// 💽️TestTicketScopeNamespaceSeparators preserves drive and UNC root identity.
func TestTicketScopeNamespaceSeparators(t *testing.T) {
 data,err:=os.ReadFile(sandbox.OriginPath("..","..","..","🔗️graphql","🧪️tests","🌿️tickets","📁️scope","🔣️.json"));if err!=nil {t.Fatal(err)}
 var vectors struct{SeparatorCases []struct{Input,Normalized,Parent string}};if err=json.Unmarshal(data,&vectors);err!=nil {t.Fatal(err)}
 for _,value:=range vectors.SeparatorCases {if actual:=NormalizeSeparators(value.Input);actual!=value.Normalized {t.Errorf("normalize %q=%q want %q",value.Input,actual,value.Normalized)};if actual:=DirName(value.Input);actual!=value.Parent {t.Errorf("parent %q=%q want %q",value.Input,actual,value.Parent)}}
}

// 🧾️TestTicketDocumentPreservesAllDeclaredState shares the durable Go/Rust document vector.
func TestTicketDocumentPreservesAllDeclaredState(t *testing.T) {
 data,err:=os.ReadFile(sandbox.OriginPath("..","..","🧪️tests","🧫️fixtures","📄️ticket-document-codec","📄️documents.json"));if err!=nil {t.Fatal(err)}
 var vectors struct{Documents []struct{Source,Text string}};if err=json.Unmarshal(data,&vectors);err!=nil {t.Fatal(err)}
 var source string;for _,entry:=range vectors.Documents {if entry.Source=="DURABLE-TICKET-STATE" {source=entry.Text}}
 if source=="" {t.Fatal("durable ticket vector required")}
 ticket,err:=DecodeTicketDocument(source);if err!=nil {t.Fatal(err)}
 first:=EncodeTicketDocument(ticket)
 var expected,actual interface{};if err=json.Unmarshal([]byte(source),&expected);err!=nil {t.Fatal(err)};if err=json.Unmarshal([]byte(first),&actual);err!=nil {t.Fatal(err)}
 if !reflect.DeepEqual(actual,expected) {t.Fatalf("durable state lost: %s",first)}
 reference,err:=json.MarshalIndent(ticket,"","  ");if err!=nil {t.Fatal(err)};if first!=string(reference) {t.Fatalf("canonical encoder differs from model JSON: %s",reference)}
 again,err:=DecodeTicketDocument(first);if err!=nil {t.Fatal(err)};if second:=EncodeTicketDocument(again);first!=second {t.Fatal("document encoding is not idempotent")}
}

// 🌳️TestOpenedChildTicketsAreVisible exercises one shared hierarchy fixture through every discovery path.
func TestOpenedChildTicketsAreVisible(t *testing.T) {
 body,err:=os.ReadFile(sandbox.OriginPath("..","..","..","🎫️tickets","🧪️tests","🧫️fixtures","child-tickets.json"))
 if err!=nil {t.Fatal(err)}
 var fixture struct{
  Date [3]int
  Open []struct{Title,Parent,Slug string}
  Hidden []struct{Slug,Parent string}
  Linked,Listed,AfterParent,AfterChild,AfterGrandchild []string
  Latest string
  Retitle struct{Title,Slug,Child,Grandchild string}
 }
 if err=json.Unmarshal(body,&fixture);err!=nil {t.Fatal(err)}
 y,m,d:=fixture.Date[0],fixture.Date[1],fixture.Date[2]
 makeID:=func(slug string) TicketID{return NewTicketID(y,m,d,slug)}
 layout:=NewTicketLayout("/repo/meta")
 memory:=NewMemoryTicketStore()
 probe:=&chronologicalReadProbe{TicketStore:memory}
 service:=NewTicketService(layout,probe,NullIssueTracker{},NewFixedTicketClock(y,m,d,"2026-02-03 12:00:00"),NewRecordingEventSink())
 for _,row:=range fixture.Open {
  opened,err:=service.Open(TicketOpenRequest{Emoji:"🎫️",Title:row.Title,Parent:row.Parent,Client:"codex",Goal:"proof",NoIssue:true,NoManagement:true})
  if err!=nil||opened.ID!=makeID(row.Slug).ID(){t.Fatalf("open %s: %v %v",row.Slug,opened.ID,err)}
 }
 for _,row:=range fixture.Hidden {
  data,err:=json.Marshal(map[string]string{"title":"Artifact","status":"open","parent":row.Parent});if err!=nil{t.Fatal(err)}
  memory.SeedFile(layout.DocumentPath(makeID(row.Slug)),string(data))
  probe.directories=nil
  if _,err:=service.ReadListed(makeID(row.Slug));err==nil{t.Fatalf("read opaque %s",row.Slug)}
  for _,dir:=range probe.directories {
   if strings.Contains(dir,"/ARTIFACT")||strings.Contains(dir,"/CRAFTED") {t.Fatalf("address traversed opaque directory %s",dir)}
  }
 }
 memory.SeedSymlink(layout.TicketDir(makeID(fixture.Linked[0])))
 memory.SeedSymlink(layout.DocumentPath(makeID(fixture.Linked[1])))
 for _,slug:=range fixture.Linked {if _,err:=service.ReadListed(makeID(slug));err==nil{t.Fatalf("read linked %s",slug)}}
 probe.directories=nil
 list,err:=service.List(&y,&m,&d);if err!=nil{t.Fatal(err)}
 var slugs []string
 for _,row:=range list{slugs=append(slugs,row.Slug)}
 if !reflect.DeepEqual(slugs,fixture.Listed){t.Fatalf("list %v, want %v",slugs,fixture.Listed)}
 for _,dir:=range probe.directories {
  for _,blocked:=range []string{"ARTIFACT","CRAFTED","WRONG","LINK-DIRECTORY","LINK-DOCUMENT",TicketGeneratedDirectory,ImportantDirName}{
   if strings.Contains(dir,"/"+blocked){t.Fatalf("walk traversed opaque directory %s",dir)}
  }
 }
 if latest,err:=service.Latest();err!=nil||latest.Slug!=fixture.Latest{t.Fatalf("latest %v: %v",latest,err)}
 probe.paths=nil
 if found,err:=service.ReadListed(makeID("FAMILY/WORK/DEEP-PROOF"));err!=nil||found.Parent!="FAMILY/WORK"{t.Fatalf("addressed grandchild %v: %v",found,err)}
 var relatives []string
 for _,path:=range probe.paths {slug:=strings.TrimPrefix(path,layout.DayDir(y,m,d)+"/");relatives=append(relatives,strings.TrimSuffix(slug,"/"+TicketDocumentName))}
 if !reflect.DeepEqual(relatives,[]string{"FAMILY/WORK","FAMILY","FAMILY/WORK/DEEP-PROOF"}){t.Fatalf("unexpected document reads %v",relatives)}
 for _,vector:=range []struct{after string;slugs []string}{
  {"FAMILY",fixture.AfterParent},{"FAMILY/WORK",fixture.AfterChild},{"FAMILY/WORK/DEEP-PROOF",fixture.AfterGrandchild},
 } {
  var rows []string
  after:=makeID(vector.after)
  service.VisitPage(&y,&m,&d,&after,func()bool{return true},func(ticket *model.Ticket)bool{rows=append(rows,ticket.Slug);return true})
  if !reflect.DeepEqual(rows,vector.slugs){t.Fatalf("after %s: %v, want %v",vector.after,rows,vector.slugs)}
 }
 probe.directories=nil
 service.VisitPage(&y,&m,&d,nil,func()bool{return true},func(*model.Ticket)bool{return false})
 if len(probe.directories)!=1 {t.Fatalf("page stop traversed later directories: %v",probe.directories)}
 if err:=memory.RemoveFile(layout.TicketDir(makeID(fixture.Linked[0])));err!=nil{t.Fatal(err)}
 if err:=memory.RemoveFile(layout.DocumentPath(makeID(fixture.Linked[1])));err!=nil{t.Fatal(err)}
 rename:=TicketChangeRequest{ID:makeID("FAMILY").ID(),Title:&fixture.Retitle.Title,NoManagement:true}
 target:=layout.DocumentPath(makeID(fixture.Retitle.Grandchild))
 memory.FailWrite(target,"descendant write refused")
 if _,err:=service.Change(rename);err==nil||!strings.Contains(err.Error(),"descendant write refused"){t.Fatalf("expected injected write error: %v",err)}
 list,err=service.List(&y,&m,&d);if err!=nil{t.Fatal(err)}
 slugs=nil;for _,row:=range list{slugs=append(slugs,row.Slug)}
 if !reflect.DeepEqual(slugs,fixture.Listed){t.Fatalf("rollback list %v, want %v",slugs,fixture.Listed)}
 memory.ClearFailure(target)
 moved,err:=service.Change(rename)
 if err!=nil||moved.ID!=makeID(fixture.Retitle.Slug).ID(){t.Fatalf("retitle %v: %v",moved,err)}
 for slug,parent:=range map[string]string{fixture.Retitle.Child:fixture.Retitle.Slug,fixture.Retitle.Grandchild:fixture.Retitle.Child}{
  row,err:=service.ReadListed(makeID(slug));if err!=nil||row.Parent!=parent{t.Fatalf("retitled descendant %s: %v %v",slug,row,err)}
 }

}

// 🏁️ TestCompetingOpenClaimsTheSamePhysicalTicket runs both requests past their initial existence checks.
func TestCompetingOpenClaimsTheSamePhysicalTicket(t *testing.T) {
    root, err := os.MkdirTemp(os.Getenv("SEMIO_TEST_ARTIFACT_DIR"), "tk-*")
    if err != nil { t.Fatal(err) }
    t.Cleanup(func() { _ = os.RemoveAll(root) })
    layout := NewTicketLayout(root)
    store := NewFileTicketStore()
    ready, begin := make(chan struct{}, 2), make(chan struct{})
    type result struct {
        client string
        err error
        events []RecordedTicketEvent
    }
    results := make(chan result, 2)
    for _, client := range []string{"codex", "claude-code"} {
        go func(client string) {
            sink := NewRecordingEventSink()
            service := NewTicketService(layout, ticketClaimBarrier{store, ready, begin}, NullIssueTracker{}, NewFixedTicketClock(26, 12, 3, "2026-12-03 11:00:00"), sink)
            _, err := service.Open(TicketOpenRequest{Title:"First Human Ticket", Emoji:"🎫️", Prompt:client, Client:client, Goal:"DASHBOARD/CREATE-TICKET", NoIssue:true, NoManagement:true})
            results <- result{client, err, sink.Recorded()}
        }(client)
    }
    for count := 0; count < 2; count++ { <-ready }
    close(begin)
    winner := ""
    for count := 0; count < 2; count++ {
        result := <-results
        if result.err != nil {
            if !strings.Contains(result.err.Error(), "ticket folder already exists") || len(result.events) != 0 { t.Fatalf("loser: %+v", result) }
            continue
        }
        if winner != "" || len(result.events) != 1 || !strings.Contains(result.events[0].Payload, result.client) { t.Fatalf("winner: %+v", result) }
        winner = result.client
    }
    if winner == "" { t.Fatal("both competing requests failed") }
    body, err := os.ReadFile(filepath.FromSlash(layout.DocumentPath(NewTicketID(26, 12, 3, "FIRST-HUMAN-TICKET"))))
    if err != nil { t.Fatal(err) }
    var document struct { Interactions []struct{ Client, Prompt string } }
    if err := json.Unmarshal(body, &document); err != nil { t.Fatal(err) }
    if len(document.Interactions) != 1 || document.Interactions[0].Client != winner || document.Interactions[0].Prompt != winner { t.Fatalf("document: %s", body) }
}

type ticketClaimBarrier struct {
    TicketStore
    ready chan<- struct{}
    begin <-chan struct{}
}

func (store ticketClaimBarrier) CreateDirectoryExclusive(path string) error {
    store.ready <- struct{}{}
    <-store.begin
    return store.TicketStore.CreateDirectoryExclusive(path)
}
