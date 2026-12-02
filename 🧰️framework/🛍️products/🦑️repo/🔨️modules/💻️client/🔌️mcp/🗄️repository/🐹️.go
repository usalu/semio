// #region 🧲️Header

// 2026 Ueli Saluz <ueli@semio-tech.com>

// #endregion 🧲️Header

package main

import (
	"context"
	"encoding/json"
	"errors"
	"io"
	"strconv"
	"strings"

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
	Read(context.Context, string) (ResourceContent, error)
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

func (ClientRepository) Read(ctx context.Context, uri string) (ResourceContent, error) {
	if err := ctx.Err(); err != nil {
		return ResourceContent{}, err
	}
	var result workspace.ToolResult
	switch uri {
	case "repo://":
		result = client.ToolCodebase()
	case "repo://bundles":
		result = client.ToolBundleList()
	case "repo://folders":
		result = client.ToolFolderList("")
	case "repo://files":
		result = client.ToolFileList("")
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
		openProperties["plan_id"] = stringField("Client plan id.")
		reopenProperties["plan_id"] = stringField("Client plan id.")
	case providers.McpClientKiro:
		openProperties["spec_id"] = stringField("Kiro spec id.")
		reopenProperties["spec_id"] = stringField("Kiro spec id.")
	}
	tools := []Tool{
		{Name: "ticket_open", Description: "Open a repository ticket.", InputSchema: object(openProperties, "emoji", "title", "prompt", "goal")},
		{Name: "ticket_close", Description: "Close a repository ticket.", InputSchema: object(map[string]Schema{"path": stringField("YY/MM/DD/SLUG path."), "summary": stringField("Completion summary."), "files": arrayField("Changed files."), "title": stringField("Updated title."), "no_management": booleanField("Skip management integration.")}, "summary")},
		{Name: "ticket_reopen", Description: "Reopen a repository ticket.", InputSchema: object(reopenProperties, "prompt")},
		{Name: "goal_open", Description: "Open a repository goal.", InputSchema: object(map[string]Schema{"title": stringField("Goal title."), "description": stringField("Goal description."), "prompt": stringField("Goal prompt."), "due_date": stringField("YYYY-MM-DD due date."), "llm": stringField("Model."), "client": stringField("Agent client."), "parent": stringField("Parent goal id."), "milestone": stringField("Management milestone."), "no_management": booleanField("Skip management integration.")}, "title", "prompt")},
		{Name: "goal_close", Description: "Close a repository goal.", InputSchema: object(map[string]Schema{"id": stringField("Goal id."), "summary": stringField("Completion summary."), "no_management": booleanField("Skip management integration.")}, "id", "summary")},
		{Name: "goal_reopen", Description: "Reopen a repository goal.", InputSchema: object(map[string]Schema{"id": stringField("Goal id."), "prompt": stringField("Additional goal prompt."), "llm": stringField("Model."), "client": stringField("Agent client."), "title": stringField("Updated title."), "description": stringField("Updated description."), "due_date": stringField("YYYY-MM-DD due date."), "no_management": booleanField("Skip management integration.")}, "id", "prompt", "llm", "client")},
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
 if err := server.RegisterTool(Tool{Name: "ticket_page", Description: "Read the next bounded page of the ticket listing. Use the cursor from repo://tickets or the preceding page; a changed listing requires restarting.", InputSchema: object(map[string]Schema{"cursor": stringField("Cursor from the preceding page.")}, "cursor"), OutputSchema: ToolResultOutputSchema()}, func(ctx context.Context, params CallToolParams, _ ProgressReporter) (CallToolResult, error) {
  var arguments struct { Cursor string `json:"cursor"` }; if err := DecodeParams(params.Arguments, &arguments); err != nil || arguments.Cursor == "" { return CallToolResult{}, errors.New("ticket cursor required") }; content, err := repository.Read(ctx,"repo://tickets"); if err != nil { return CallToolResult{}, err }; page, next, err := ticketPage(content.Text, arguments.Cursor, pageSize); if err != nil { return CallToolResult{}, err }; data, err := json.Marshal(map[string]string{"text":page,"nextCursor":next}); if err != nil { return CallToolResult{}, err }; return CallToolResult{Content: []Content{{Type:"text",Text:string(data)}}, StructuredContent: data, OutputSchemaDeclared: true}, nil
 }); err != nil { return nil, err }
	resources := []Resource{
		{URI: "repo://", Name: "repo", MIMEType: "text/plain"},
		{URI: "repo://bundles", Name: "bundles", MIMEType: "text/plain"},
		{URI: "repo://folders", Name: "folders", MIMEType: "text/plain"},
		{URI: "repo://files", Name: "files", MIMEType: "text/plain"},
		{URI: "repo://tickets", Name: "tickets", Description: "First bounded page of the ticket listing; use ticket_page with its next cursor for the rest.", MIMEType: "text/plain"},
		{URI: "repo://goals", Name: "goals", MIMEType: "text/plain"},
		{URI: "repo://policies", Name: "policies", MIMEType: "text/plain"},
		{URI: "repo://contributors", Name: "contributors", MIMEType: "text/plain"},
	}
	for _, schema := range resources {
		uri := schema.URI
		if err := server.RegisterResource(schema, func(ctx context.Context, _ ReadResourceParams, progress ProgressReporter) (ReadResourceResult, error) {
			if err := progress.Report(ctx, 0, nil, "started"); err != nil {
				return ReadResourceResult{}, err
			}
			content, err := repository.Read(ctx, uri)
			if err != nil {
				return ReadResourceResult{}, err
			}
   if uri == "repo://tickets" { page, next, err := ticketPage(content.Text, "", pageSize); if err != nil { return ReadResourceResult{}, err }; content.Text = page; if next != "" { content.Text += "\nNext page: call ticket_page with cursor " + next } }
			return ReadResourceResult{Contents: []ResourceContent{content}}, nil
		}); err != nil {
			return nil, err
		}
	}
	for _, name := range []string{"enhance", "refactor", "test", "comply"} {
		promptName := name
		schema := Prompt{Name: promptName, Arguments: []PromptArgument{{Name: "prompt", Required: true}}}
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
