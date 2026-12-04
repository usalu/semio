// #region 🧲️Header

// 2026 Ueli Saluz <ueli@semio-tech.com>

// #endregion 🧲️Header

package main

import (
	"context"
 "bytes"
 "sort"
 "time"
	"crypto/sha256"
	"encoding/hex"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"net/url"
	"path/filepath"
	"slices"
	"strconv"
	"strings"
	"unicode"
	"unicode/utf16"
	"unicode/utf8"

	client "github.com/usalu/semio/repo/cli"
	"github.com/usalu/semio/repo/providers"
	"github.com/usalu/semio/repo/tickets"
	"github.com/usalu/semio/repo/workspace"
)

// #region 🔗️DomainBoundary

type RepositoryResult struct {
	Text       string
	Structured json.RawMessage
	IsError    bool
}

type RepositoryHandlers interface {
	Call(context.Context, string, json.RawMessage) (RepositoryResult, error)
	Read(context.Context, string, int, ProgressReporter) (ResourceContent, error)
	Prompt(context.Context, string, map[string]string) (GetPromptResult, error)
}

type ClientRepository struct {
	profile providers.McpClientKind
}

func NewClientRepository(profile providers.McpClientKind) ClientRepository {
	if profile == "" {
		profile = providers.McpClientGeneric
	}
	return ClientRepository{profile: profile}
}

func (repository ClientRepository) Call(ctx context.Context, name string, raw json.RawMessage) (RepositoryResult, error) {
	if err := ctx.Err(); err != nil {
		return RepositoryResult{}, err
	}
	var result workspace.ToolResult
	switch name {
	case "ticket_open":
		var params struct {
			Emoji        string `json:"emoji"`
			Title        string `json:"title"`
			Prompt       string `json:"prompt"`
			Goal         string `json:"goal"`
			Client       string `json:"client"`
			LLM          string `json:"llm"`
			Effort       string `json:"effort"`
			Draft        string `json:"draft"`
			Parent       string `json:"parent"`
			Issue        string `json:"issue"`
			PlanID       string `json:"plan_id"`
			SpecID       string `json:"spec_id"`
			NoIssue      bool   `json:"no_issue"`
			NoManagement bool   `json:"no_management"`
		}
		if err := DecodeParams(raw, &params); err != nil || params.Emoji == "" || params.Title == "" || params.Prompt == "" || params.Goal == "" {
			return RepositoryResult{}, &HandlerError{Code: -32010, Message: "invalid ticket_open arguments"}
		}
		result = client.ToolTicketOpen(params.Emoji, params.Title, params.Prompt, params.LLM, params.Effort, params.Client, params.Draft, params.NoIssue, params.Goal, params.Parent, params.NoManagement, params.Issue, repository.profile, params.PlanID, params.SpecID)
	case "ticket_close":
		var params struct {
			Path         string   `json:"path"`
			Summary      string   `json:"summary"`
			Files        []string `json:"files"`
			Title        string   `json:"title"`
			NoManagement bool     `json:"no_management"`
		}
		if err := DecodeParams(raw, &params); err != nil || params.Summary == "" {
			return RepositoryResult{}, &HandlerError{Code: -32010, Message: "invalid ticket_close arguments"}
		}
		year, month, day, slug, err := resolveTicketPath(params.Path)
		if err != nil {
			return RepositoryResult{}, &HandlerError{Code: -32010, Message: "invalid ticket path"}
		}
		result = client.ToolTicketClose(year, month, day, slug, params.Summary, params.Files, params.Title, params.NoManagement)
	case "ticket_reopen":
		var params struct {
			Path         string `json:"path"`
			Prompt       string `json:"prompt"`
			LLM          string `json:"llm"`
			Effort       string `json:"effort"`
			Client       string `json:"client"`
			Draft        string `json:"draft"`
			Title        string `json:"title"`
			Goal         string `json:"goal"`
			Parent       string `json:"parent"`
			PlanID       string `json:"plan_id"`
			SpecID       string `json:"spec_id"`
			NoManagement bool   `json:"no_management"`
		}
		if err := DecodeParams(raw, &params); err != nil || strings.TrimSpace(params.Prompt) == "" {
			return RepositoryResult{}, &HandlerError{Code: -32010, Message: "invalid ticket_reopen arguments"}
		}
		year, month, day, slug, err := resolveTicketPath(params.Path)
		if err != nil {
			return RepositoryResult{}, &HandlerError{Code: -32010, Message: "invalid ticket path"}
		}
		result = client.ToolTicketReopen(year, month, day, slug, params.Prompt, params.LLM, params.Effort, params.Client, params.Draft, params.Title, params.Goal, params.Parent, params.NoManagement, repository.profile, params.PlanID, params.SpecID)
	case "goal_open":
		var params struct {
			Title        string `json:"title"`
			Description  string `json:"description"`
			Prompt       string `json:"prompt"`
			DueDate      string `json:"due_date"`
			LLM          string `json:"llm"`
			Client       string `json:"client"`
			Parent       string `json:"parent"`
			Milestone    string `json:"milestone"`
			NoManagement bool   `json:"no_management"`
		}
		if err := DecodeParams(raw, &params); err != nil || params.Title == "" || params.Prompt == "" {
			return RepositoryResult{}, &HandlerError{Code: -32010, Message: "invalid goal_open arguments"}
		}
		result = client.ToolGoalCreate(params.Title, params.Description, params.Prompt, params.DueDate, params.LLM, params.Client, params.NoManagement, params.Parent, params.Milestone)
	case "goal_close":
		var params struct {
			ID           string `json:"id"`
			Summary      string `json:"summary"`
			NoManagement bool   `json:"no_management"`
		}
		if err := DecodeParams(raw, &params); err != nil || params.ID == "" || params.Summary == "" {
			return RepositoryResult{}, &HandlerError{Code: -32010, Message: "invalid goal_close arguments"}
		}
		result = client.ToolGoalClose(params.ID, params.Summary, params.NoManagement)
	case "goal_reopen":
		var params struct {
			ID           string `json:"id"`
			Prompt       string `json:"prompt"`
			LLM          string `json:"llm"`
			Client       string `json:"client"`
			Title        string `json:"title"`
			Description  string `json:"description"`
			DueDate      string `json:"due_date"`
			NoManagement bool   `json:"no_management"`
		}
		if err := DecodeParams(raw, &params); err != nil || params.ID == "" || params.Prompt == "" || params.LLM == "" || params.Client == "" {
			return RepositoryResult{}, &HandlerError{Code: -32010, Message: "invalid goal_reopen arguments"}
		}
		result = client.ToolGoalReopen(params.ID, params.Prompt, params.LLM, params.Client, params.Title, params.Description, params.DueDate, params.NoManagement)
	default:
		return RepositoryResult{}, &HandlerError{Code: -32010, Message: "tool not found"}
	}
	if err := ctx.Err(); err != nil {
		return RepositoryResult{}, err
	}
	return repositoryResult(result)
}

func (ClientRepository) Read(ctx context.Context, uri string, budget int, progress ProgressReporter) (ResourceContent, error) {
	if err := ctx.Err(); err != nil {
		return ResourceContent{}, err
	}
	var result workspace.ToolResult
	switch uri {
	case "repo://":
		result = client.ToolCodebase()
	case "repo://bundles":
		result = client.ToolBundleList()
	case "repo://folders", "repo://files":
		root, bound := workspace.LookupRootDir()
		if !bound {
			return ResourceContent{}, errors.New("mcp: repository root required")
		}
		return fixedInventory(ctx, root, uri, budget, progress)
	case "repo://tickets":
		result = client.ToolTicketList(nil, nil, nil)
	case "repo://goals":
		result = client.ToolGoalList()
	case "repo://policies":
		result = client.ToolPolicyList()
	case "repo://contributors":
		result = client.ToolContributorList()
	default:
		return ResourceContent{}, errors.New("mcp: resource not found")
	}
	converted, err := repositoryResult(result)
	if err != nil {
		return ResourceContent{}, err
	}
	if converted.IsError {
		return ResourceContent{}, errors.New("mcp: resource handler failed")
	}
	return ResourceContent{URI: uri, MIMEType: "text/plain", Text: converted.Text}, nil
}

type inventoryPageRequest struct {
	collection, directory, scope, after string
	limit int
}

func fixedInventory(ctx context.Context, root, uri string, budget int, progress ProgressReporter) (ResourceContent, error) {
	collection := strings.TrimPrefix(uri, "repo://")
	prefix := `{"repo":{"` + collection + `":[`
	size := len(prefix) + 3
	type entry struct { path string; row []byte }
	var rows []entry
	var failed error
	last := time.Now()
	scanned := 0
	check := func() bool {
		scanned++
		if ctx.Err() != nil { return false }
		if scanned % 128 == 0 && time.Since(last) >= 250*time.Millisecond {
			last = time.Now()
			failed = progress.Report(ctx, float64(scanned), nil, "Reading repository paths / Repository-Pfade werden gelesen")
		}
		return failed == nil
	}
	err := client.VisitMcpInventory(root, "", "", collection == "folders", check, func(item client.McpInventoryItem) bool {
		value := map[string]any{"id":item.ID, "path":item.Path, "name":item.Name, "kind":item.Kind}
		if item.Extension != nil { value["extension"] = *item.Extension }
		row, err := json.Marshal(value)
		if err != nil { failed = err; return false }
		size += len(row) + bytes.Count(row, []byte{'"'}) + bytes.Count(row, []byte{'\\'})
		if len(rows) != 0 { size++ }
		if size > budget {
			failed = &HandlerError{Code: CodePayloadTooLarge, Message:"Read " + uri + "/page for a bounded path listing."}
			return false
		}
		rows = append(rows, entry{item.Path,row})
		return true
	})
	if failed != nil { return ResourceContent{}, failed }
	if err != nil { return ResourceContent{}, err }
	if ctx.Err() != nil { return ResourceContent{}, ctx.Err() }
	sort.Slice(rows, func(i,j int) bool { return rows[i].path < rows[j].path })
	var output strings.Builder
	output.WriteString(prefix)
	for i, entry := range rows {
		if i>0 { output.WriteByte(',') }
		output.Write(entry.row)
	}
	output.WriteString("]}}")
	return ResourceContent{URI:uri,MIMEType:"application/json",Text:output.String()},nil
}

func invalidInventory(message string) error {
	return &HandlerError{Code: CodeInvalidParams, Message: message}
}

func inventoryPath(path string) bool {
	if path == "" || !utf8.ValidString(path) || len(utf16.Encode([]rune(path))) > 256 {
		return false
	}
	for _, part := range strings.Split(path, "/") {
		if part == "" || part == "." || part == ".." || strings.ContainsAny(part, "\\:") || strings.ContainsFunc(part, unicode.IsControl) {
			return false
		}
	}
	return true
}

func inventoryArguments(uri, message string, admitted ...string) (map[string]string, error) {
	if strings.ContainsRune(uri, '#') {
		return nil, invalidInventory(message)
	}
	_, query, _ := strings.Cut(uri, "?")
	values := make(map[string]string)
	if query == "" {
		return values, nil
	}
	for _, field := range strings.Split(query, "&") {
		rawName, rawValue, found := strings.Cut(field, "=")
		name, nameErr := url.QueryUnescape(rawName)
		value, valueErr := url.QueryUnescape(rawValue)
		_, duplicate := values[name]
		if !found || nameErr != nil || valueErr != nil || !utf8.ValidString(value) || duplicate || !slices.Contains(admitted,name) {
			return nil, invalidInventory(message)
		}
		values[name] = value
	}
	return values, nil
}

func inventoryLimit(values map[string]string, defaultLimit, maximum int) (int,error) {
	limit, found := values["limit"]
	if !found {
		return defaultLimit,nil
	}
	value, err := strconv.Atoi(limit)
	if err != nil || value < 1 || value > maximum || strings.ContainsFunc(limit, func(r rune) bool { return r < '0' || r > '9' }) {
		return 0, invalidInventory("invalid limit")
	}
	return value,nil
}

func inventoryScope(root, collection, scope string) string {
	return fmt.Sprintf("v1.%x.", sha256.Sum256([]byte(root+"\x00"+collection+"\x00"+scope)))
}

func inventoryCursor(scope, cursor string, maximum int) (string,error) {
	token, bound := strings.CutPrefix(cursor, scope)
	if !bound || len(token) > maximum*8 || token != strings.ToLower(token) {
		return "", invalidInventory("invalid cursor")
	}
	value, err := hex.DecodeString(token)
	if err != nil || !utf8.Valid(value) {
		return "", invalidInventory("invalid cursor")
	}
	return string(value),nil
}

func writeInventoryCursor(scope, key string) string {
	return scope + hex.EncodeToString([]byte(key))
}

func parseInventoryPage(uri, root string) (inventoryPageRequest, error) {
	base, _, _ := strings.Cut(uri, "?")
	var request inventoryPageRequest
	if strings.ContainsRune(uri, '#') {
		return request, invalidInventory("invalid path page query")
	}
	switch base {
	case "repo://files/page":
		request.collection = "files"
	case "repo://folders/page":
		request.collection = "folders"
	default:
		return request, invalidInventory("invalid path collection")
	}
	values, err := inventoryArguments(uri, "invalid path page query", "directory","limit","cursor")
	if err != nil {
		return request,err
	}
	request.directory = values["directory"]
	if request.directory != "" && !inventoryPath(request.directory) {
		return request, invalidInventory("invalid directory")
	}
	request.limit, err = inventoryLimit(values,64,128)
	if err != nil {
		return request,err
	}
	request.scope = inventoryScope(root,request.collection,request.directory)
	if cursor, found := values["cursor"]; found {
		request.after, err = inventoryCursor(request.scope,cursor,256)
		if err != nil || !inventoryPath(request.after) ||
			(request.directory != "" && request.after != request.directory && !strings.HasPrefix(request.after, request.directory+"/")) ||
			(request.collection == "files" && request.after == request.directory) {
			return request, invalidInventory("invalid cursor")
		}
	}
	return request, nil
}

func (request inventoryPageRequest) render(items []client.McpInventoryItem, budget int) (string, error) {
	more := len(items) > request.limit
	if more { items = items[:request.limit] }
	response := struct {
		Version int `json:"version"`
		Directory string `json:"directory"`
		Items []client.McpInventoryItem `json:"items"`
		NextCursor string `json:"nextCursor,omitempty"`
	}{Version: 1, Directory: request.directory, Items: items}
	for {
		if more {
			if len(response.Items) == 0 { return "", &HandlerError{Code: -32010, Message:"path page exceeds payload limit"} }
			response.NextCursor = writeInventoryCursor(request.scope,response.Items[len(response.Items)-1].Path)
		}
		document, err := json.Marshal(response)
		if err != nil { return "", err }
		if len(document) <= budget { return string(document), nil }
		if len(response.Items) == 0 { return "", &HandlerError{Code: -32010, Message:"path page exceeds payload limit"} }
		response.Items = response.Items[:len(response.Items)-1]
		more = true
	}
}

// 🗂️ ReadCollectionPage serves one bounded collection resource from the physical repository root.
func (ClientRepository) ReadCollectionPage(ctx context.Context, uri string, budget int, progress ProgressReporter) (ResourceContent, error) {
	root, bound := workspace.LookupRootDir()
	if !bound { return ResourceContent{}, invalidInventory("repository root unavailable") }
	root, err := filepath.EvalSymlinks(root)
	if err != nil { return ResourceContent{}, invalidInventory("repository root unavailable") }
	if base, _, _ := strings.Cut(uri,"?"); base == "repo://tickets/page" {
		return readDatedTicketPage(ctx, root, uri, budget, progress)
	}
	request, err := parseInventoryPage(uri, filepath.ToSlash(root))
	if err != nil { return ResourceContent{}, err }
	if !client.ValidateMcpInventoryDirectory(root, request.directory) { return ResourceContent{}, invalidInventory("invalid directory") }
	if err := progress.Report(ctx, 0, nil, "Scanning repository paths"); err != nil { return ResourceContent{}, err }
	var scanned int
	var progressErr error
	items := make([]client.McpInventoryItem, 0, request.limit+1)
	err = client.VisitMcpInventory(root, request.directory, request.after, request.collection == "folders", func() bool {
		if ctx.Err() != nil { return false }
		scanned++
		if scanned%256 == 0 { progressErr = progress.Report(ctx, float64(scanned), nil, "Scanning repository paths") }
		return progressErr == nil
	}, func(item client.McpInventoryItem) bool {
		if inventoryPath(item.Path) { items = append(items, item) }
		return len(items) <= request.limit
	})
	if err != nil { return ResourceContent{}, err }
	if err := ctx.Err(); err != nil { return ResourceContent{}, err }
	if progressErr != nil { return ResourceContent{}, progressErr }
	text, err := request.render(items, budget)
	if err != nil { return ResourceContent{}, err }
	if err := progress.Report(ctx, float64(scanned+1), nil, "Path page ready"); err != nil { return ResourceContent{}, err }
	return ResourceContent{URI: uri, MIMEType: "application/json", Text: text}, nil
}

func (ClientRepository) Prompt(ctx context.Context, name string, arguments map[string]string) (GetPromptResult, error) {
	if err := ctx.Err(); err != nil {
		return GetPromptResult{}, err
	}
	prompt := arguments["prompt"]
	var instruction string
	switch name {
	case "enhance":
		instruction = "Enhance the request while preserving its intent and constraints."
	case "refactor":
		instruction = "Refactor the requested scope completely and preserve observable behavior."
	case "test":
		instruction = "Test the requested scope with executable success and hostile cases."
	case "comply":
		instruction = "Apply the repository instructions and resolve every in-scope breach."
	default:
		return GetPromptResult{}, errors.New("mcp: prompt not found")
	}
	return GetPromptResult{Description: instruction, Messages: []PromptMessage{{Role: "user", Content: Content{Type: "text", Text: instruction + "\n\n" + prompt}}}}, nil
}

func repositoryResult(result workspace.ToolResult) (RepositoryResult, error) {
	structured, err := json.Marshal(result.Data)
	if err != nil {
		return RepositoryResult{}, errors.New("mcp: repository result encoding failed")
	}
	var text strings.Builder
	for index, line := range result.Output.Lines {
		if index > 0 {
			text.WriteByte('\n')
		}
		text.WriteString(line.Text)
	}
	if result.Error != "" {
		if text.Len() > 0 {
			text.WriteByte('\n')
		}
		text.WriteString(result.Error)
	}
	return RepositoryResult{Text: text.String(), Structured: structured, IsError: result.Error != "" || result.Output.ExitCode != 0}, nil
}

// 📄️ticketPage uses the shared bounded ticket listing contract.
func ticketPage(text, cursor string, size int) (string, string, error) { return workspace.TicketPage(text, cursor, size) }

func resolveTicketPath(path string) (int, int, int, string, error) {
	if path == "" {
		ticket, err := tickets.LatestTicket()
		if err != nil || ticket == nil {
			return 0, 0, 0, "", errors.New("mcp: ticket not found")
		}
		return ticket.Year, ticket.Month, ticket.Day, ticket.Slug, nil
	}
	parts := strings.Split(strings.Trim(path, "/"), "/")
	if len(parts) != 4 || parts[3] == "" {
		return 0, 0, 0, "", errors.New("mcp: invalid ticket path")
	}
	year, yearErr := strconv.Atoi(parts[0])
	month, monthErr := strconv.Atoi(parts[1])
	day, dayErr := strconv.Atoi(parts[2])
	if yearErr != nil || monthErr != nil || dayErr != nil || year < 0 || year > 99 || month < 1 || month > 12 || day < 1 || day > 31 {
		return 0, 0, 0, "", errors.New("mcp: invalid ticket path")
	}
	return year, month, day, parts[3], nil
}

// #endregion 🔗️DomainBoundary

// #region 🏭️ProductionServer

// 📖️RepositoryInstructions tell an agent how to use the server; they name no default build tool, because the build policy owns that choice, and they are English first, German second.
const RepositoryInstructions = "Use repository tools and resources through their owned schemas. Build, test and inspect through the build tools (run, test, run_many, affected, show_projects, graph, leases_status, capacity_status, cache_status, ...): each maps one to one onto an operation of the tool-neutral repo catalogue (repo run <project>:<target>, repo tools setup all, ...), returns a structured result, reports progress and stops when cancelled, so never start the underlying build tools yourself. The build policy chooses the default build tool; select another with the tool argument (--tool=nx|bazel) and read the tool from the result. Nested tasks inherit SEMIO_BUILD_TOOL. Pass agent to attribute leases, capacity grants and cache lanes to one agent; queries read the sealed graph (graph_policy=current) and never wait for a rebuild; pass language=en|de, no language is assumed. Deutsch: Bauen, Testen und Untersuchen laufen über die Build-Werkzeuge (run, test, run_many, affected, show_projects, graph, leases_status, capacity_status, cache_status, ...): jedes bildet genau eine Operation des werkzeugneutralen repo-Katalogs ab, liefert ein strukturiertes Ergebnis, meldet Fortschritt und endet bei Abbruch; die zugrunde liegenden Build-Werkzeuge nie selbst starten. Die Build-Richtlinie wählt das Standardwerkzeug; ein anderes wählt das Argument tool (--tool=nx|bazel), das ausgeführte Werkzeug steht im Ergebnis. Mit agent werden Leases, Kapazitätszusagen und Cache-Lanes einem Agenten zugeordnet; Abfragen lesen den versiegelten Graphen (graph_policy=current) und warten nie auf einen Neuaufbau; language=en|de angeben, es wird keine Sprache angenommen."

func NewRepositoryServer(repository RepositoryHandlers) (*Server, error) {
	return NewRepositoryServerFor(repository, providers.McpClientGeneric)
}

func NewRepositoryServerFor(repository RepositoryHandlers, profile providers.McpClientKind) (*Server, error) {
	return NewRepositoryServerWithLimitsFor(repository, profile, ProductionLimits())
}

func NewRepositoryServerWithLimits(repository RepositoryHandlers, limits Limits) (*Server, error) {
	return NewRepositoryServerWithLimitsFor(repository, providers.McpClientGeneric, limits)
}

func NewRepositoryServerWithLimitsFor(repository RepositoryHandlers, profile providers.McpClientKind, limits Limits) (*Server, error) {
	if repository == nil {
		return nil, errors.New("mcp: repository handlers are required")
	}
	resolvedProfile, err := providers.ParseMcpClientKind(string(profile))
	if err != nil {
		return nil, err
	}
	server, err := NewServer(Config{ServerInfo: Implementation{Name: providers.McpServerName(resolvedProfile), Version: "1.0.0"}, Instructions: RepositoryInstructions, Limits: limits})
	if err != nil {
		return nil, err
	}
	object := func(properties map[string]Schema, required ...string) Schema {
		additional := false
		return Schema{Type: "object", Properties: properties, Required: required, AdditionalProperties: &additional}
	}
	stringField := func(description string) Schema { return Schema{Type: "string", Description: description} }
	booleanField := func(description string) Schema { return Schema{Type: "boolean", Description: description} }
	arrayField := func(description string) Schema {
		return Schema{Type: "array", Description: description, Items: &Schema{Type: "string"}}
	}
	openProperties := map[string]Schema{"emoji": stringField("Ticket emoji."), "title": stringField("Ticket title."), "prompt": stringField("Task description."), "goal": stringField("Goal id."), "client": stringField("Agent client."), "llm": stringField("Model."), "effort": stringField("Reasoning effort."), "draft": stringField("Draft id."), "parent": stringField("Parent ticket."), "issue": stringField("Existing issue URL."), "no_issue": booleanField("Skip issue creation."), "no_management": booleanField("Skip management integration.")}
	reopenProperties := map[string]Schema{"path": stringField("YY/MM/DD/SLUG path."), "prompt": stringField("Additional task description."), "client": stringField("Agent client."), "llm": stringField("Model."), "effort": stringField("Reasoning effort."), "draft": stringField("Draft id."), "title": stringField("Updated title."), "goal": stringField("Goal id."), "parent": stringField("Parent ticket."), "no_management": booleanField("Skip management integration.")}
	reopenProperties["prompt"] = Schema{Type: "string", Description: "Additional task description.", MinLength: 1, Pattern: `\S`}
	switch resolvedProfile {
	case providers.McpClientCopilot, providers.McpClientClaude, providers.McpClientCodex:
		openProperties["plan_id"] = stringField(client.McpDescription(resolvedProfile, "arg_plan_id"))
		reopenProperties["plan_id"] = stringField(client.McpDescription(resolvedProfile, "arg_plan_id"))
	case providers.McpClientKiro:
		openProperties["spec_id"] = stringField(client.McpDescription(resolvedProfile, "arg_spec_id"))
		reopenProperties["spec_id"] = stringField(client.McpDescription(resolvedProfile, "arg_spec_id"))
	}
	tools := []Tool{
		{Name: "ticket_open", Description: client.McpDescription(resolvedProfile, "tool_ticket_open"), InputSchema: object(openProperties, "emoji", "title", "prompt", "goal")},
		{Name: "ticket_close", Description: client.McpDescription(resolvedProfile, "tool_ticket_close"), InputSchema: object(map[string]Schema{"path": stringField("YY/MM/DD/SLUG path."), "summary": stringField("Completion summary."), "files": arrayField("Changed files."), "title": stringField("Updated title."), "no_management": booleanField("Skip management integration.")}, "summary")},
		{Name: "ticket_reopen", Description: client.McpDescription(resolvedProfile, "tool_ticket_reopen"), InputSchema: object(reopenProperties, "prompt")},
		{Name: "goal_open", Description: client.McpDescription(resolvedProfile, "tool_goal_open"), InputSchema: object(map[string]Schema{"title": stringField("Goal title."), "description": stringField("Goal description."), "prompt": stringField("Goal prompt."), "due_date": stringField("YYYY-MM-DD due date."), "llm": stringField("Model."), "client": stringField("Agent client."), "parent": stringField("Parent goal id."), "milestone": stringField("Management milestone."), "no_management": booleanField("Skip management integration.")}, "title", "prompt")},
		{Name: "goal_close", Description: client.McpDescription(resolvedProfile, "tool_goal_close"), InputSchema: object(map[string]Schema{"id": stringField("Goal id."), "summary": stringField("Completion summary."), "no_management": booleanField("Skip management integration.")}, "id", "summary")},
		{Name: "goal_reopen", Description: client.McpDescription(resolvedProfile, "tool_goal_reopen"), InputSchema: object(map[string]Schema{"id": stringField("Goal id."), "prompt": stringField("Additional goal prompt."), "llm": stringField("Model."), "client": stringField("Agent client."), "title": stringField("Updated title."), "description": stringField("Updated description."), "due_date": stringField("YYYY-MM-DD due date."), "no_management": booleanField("Skip management integration.")}, "id", "prompt", "llm", "client")},
	}
	for _, schema := range tools {
		schema.OutputSchema = ToolResultOutputSchema()
		name, declared := schema.Name, schema.OutputSchema != nil
		if err := server.RegisterTool(schema, func(ctx context.Context, params CallToolParams, progress ProgressReporter) (CallToolResult, error) {
			if err := progress.Report(ctx, 0, nil, "started"); err != nil {
				return CallToolResult{}, err
			}
			result, err := repository.Call(ctx, name, params.Arguments)
			if err != nil {
				return CallToolResult{}, err
			}
			if err := progress.Report(ctx, 1, nil, "completed"); err != nil {
				return CallToolResult{}, err
			}
			return CallToolResult{Content: []Content{{Type: "text", Text: result.Text}}, StructuredContent: result.Structured, IsError: result.IsError, OutputSchemaDeclared: declared}, nil
		}); err != nil {
			return nil, err
		}
	}
 pageSize := limits.MaxPayloadBytes / 16; if pageSize > 16384 { pageSize = 16384 }; if pageSize < 1 { pageSize = 1 }
 if err := server.RegisterTool(Tool{Name: "ticket_page", Description: client.McpDescription(resolvedProfile, "tool_ticket_page"), InputSchema: object(map[string]Schema{"cursor": stringField("Cursor from the preceding page.")}, "cursor"), OutputSchema: ToolResultOutputSchema()}, func(ctx context.Context, params CallToolParams, progress ProgressReporter) (CallToolResult, error) {
  var arguments struct { Cursor string `json:"cursor"` }; if err := DecodeParams(params.Arguments, &arguments); err != nil || arguments.Cursor == "" { return CallToolResult{}, errors.New("ticket cursor required") }; content, err := repository.Read(ctx,"repo://tickets",server.config.Limits.MaxPayloadBytes,progress); if err != nil { return CallToolResult{}, err }; page, next, err := ticketPage(content.Text, arguments.Cursor, pageSize); if err != nil { return CallToolResult{}, err }; data, err := json.Marshal(map[string]string{"text":page,"nextCursor":next}); if err != nil { return CallToolResult{}, err }; return CallToolResult{Content: []Content{{Type:"text",Text:string(data)}}, StructuredContent: data, OutputSchemaDeclared: true}, nil
 }); err != nil { return nil, err }
	resources := []Resource{
		{URI: "repo://", Name: "repo", Description: client.McpDescription(resolvedProfile, "res_root"), MIMEType: "text/plain"},
		{URI: "repo://bundles", Name: "bundles", Description: client.McpDescription(resolvedProfile, "res_bundles"), MIMEType: "text/plain"},
		{URI: "repo://folders", Name: "folders", Description: client.McpDescription(resolvedProfile, "res_folders"), MIMEType: "application/json"},
		{URI: "repo://files", Name: "files", Description: client.McpDescription(resolvedProfile, "res_files"), MIMEType: "application/json"},
		{URI: "repo://tickets", Name: "tickets", Description: "First bounded page of the ticket listing; use ticket_page with its next cursor for the rest.", MIMEType: "text/plain"},
		{URI: "repo://goals", Name: "goals", Description: client.McpDescription(resolvedProfile, "res_goals"), MIMEType: "text/plain"},
		{URI: "repo://policies", Name: "policies", Description: client.McpDescription(resolvedProfile, "res_policies"), MIMEType: "text/plain"},
		{URI: "repo://contributors", Name: "contributors", Description: client.McpDescription(resolvedProfile, "res_contributors"), MIMEType: "text/plain"},
	}
	for _, schema := range resources {
		uri := schema.URI
		if err := server.RegisterResource(schema, func(ctx context.Context, _ ReadResourceParams, progress ProgressReporter) (ReadResourceResult, error) {
			if err := progress.Report(ctx, 0, nil, "started"); err != nil {
				return ReadResourceResult{}, err
			}
			content, err := repository.Read(ctx, uri, server.config.Limits.MaxPayloadBytes, progress)
			if err != nil {
				return ReadResourceResult{}, err
			}
   if uri == "repo://tickets" { page, next, err := ticketPage(content.Text, "", pageSize); if err != nil { return ReadResourceResult{}, err }; content.Text = page; if next != "" { content.Text += "\nNext page: call ticket_page with cursor " + next } }
			return ReadResourceResult{Contents: []ResourceContent{content}}, nil
		}); err != nil {
			return nil, err
		}
	}
	if paged, ok := repository.(interface {
		ReadCollectionPage(context.Context, string, int, ProgressReporter) (ResourceContent, error)
	}); ok {
		pathBudget := min(65536, server.config.Limits.MaxPayloadBytes/8)
		templates := []ResourceTemplate{ticketPageTemplate()}
		for _, collection := range []string{"files", "folders"} {
			templates = append(templates, ResourceTemplate{URITemplate: "repo://"+collection+"/page{?directory,limit,cursor}", Name: collection+"-page", MIMEType: "application/json",
				Description:"Page of repository "+collection+". Directory is relative to the repository root. Pass nextCursor as cursor with the same directory to continue."})
		}
		for _, template := range templates {
			if err := server.registerQueryResource(template, func(ctx context.Context, params ReadResourceParams, progress ProgressReporter) (ReadResourceResult, error) {
				content, err := paged.ReadCollectionPage(ctx, params.URI, pathBudget, progress)
				if err != nil { return ReadResourceResult{}, err }
				return ReadResourceResult{Contents: []ResourceContent{content}}, nil
			}); err != nil { return nil, err }
		}
	}
	for _, name := range []string{"enhance", "refactor", "test", "comply"} {
		promptName := name
		schema := Prompt{Name: promptName, Description: client.McpDescription(resolvedProfile, "prompt_"+promptName), Arguments: []PromptArgument{{Name: "prompt", Required: true}}}
		if err := server.RegisterPrompt(schema, func(ctx context.Context, params GetPromptParams, _ ProgressReporter) (GetPromptResult, error) {
			return repository.Prompt(ctx, promptName, params.Arguments)
		}); err != nil {
			return nil, err
		}
	}
	return server, nil
}

type stdioTransport struct {
	reader io.Reader
	writer io.Writer
}

func (transport stdioTransport) Read(data []byte) (int, error)  { return transport.reader.Read(data) }
func (transport stdioTransport) Write(data []byte) (int, error) { return transport.writer.Write(data) }
func (stdioTransport) Close() error                             { return nil }

// #endregion 🏭️ProductionServer
