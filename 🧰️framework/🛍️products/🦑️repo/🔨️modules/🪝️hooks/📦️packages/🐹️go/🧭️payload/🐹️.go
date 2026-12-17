// #region 🧲️Header

// 2026 Ueli Saluz <ueli@semio-tech.com>

// 🧭️payload carries the hook payload readers: nested lookups, tool, command, session, checkpoint and search extraction, and the plan steps.

// #endregion 🧲️Header

package hooks

import (
	json "encoding/json"
	fmt "fmt"
	os "os"
	sort "sort"
	strconv "strconv"
	strings "strings"

	model "github.com/usalu/semio/repo/model"
	todos "github.com/usalu/semio/repo/todos"
)

// #region 🧭️PayloadReading

// 🔍️DecodeHookInput answers the payload object, when the input is a JSON object at all.
func DecodeHookInput(input json.RawMessage) map[string]interface{} {
	return decodeHookInputMap(input)
}

// 🪆️FindNestedString answers the first non-blank string reachable under any of keys, searched
// breadth-first at each level then depth-first into every child, visiting children in key order.
func FindNestedString(input json.RawMessage, keys ...string) string {
	if len(input) == 0 {
		return ""
	}
	var decoded interface{}
	if err := json.Unmarshal(input, &decoded); err != nil {
		return ""
	}
	return findNestedOrdered(decoded, keys)
}

func findNestedOrdered(value interface{}, keys []string) string {
	switch typed := value.(type) {
	case map[string]interface{}:
		for _, key := range keys {
			if raw, ok := typed[key].(string); ok && strings.TrimSpace(raw) != "" {
				return strings.TrimSpace(raw)
			}
		}
		names := make([]string, 0, len(typed))
		for name := range typed {
			names = append(names, name)
		}
		sort.Strings(names)
		for _, name := range names {
			if found := findNestedOrdered(typed[name], keys); found != "" {
				return found
			}
		}
	case []interface{}:
		for _, nested := range typed {
			if found := findNestedOrdered(nested, keys); found != "" {
				return found
			}
		}
	}
	return ""
}

// 🗺️ExtractToolInputMap answers the `tool_input` object, at the top level or under `event` or `native.event`.
func ExtractToolInputMap(input json.RawMessage) map[string]interface{} {
	return extractToolInputMapFromData(decodeHookInputMap(input))
}

// 🔹️ExtractCommand answers the shell command the payload carries.
func ExtractCommand(input json.RawMessage) string {
	if len(input) == 0 {
		return ""
	}
	var literal string
	if err := json.Unmarshal(input, &literal); err == nil {
		return strings.TrimSpace(literal)
	}
	decoded := decodeHookInputMap(input)
	if decoded == nil {
		return ""
	}
	if toolInput := extractToolInputMapFromData(decoded); len(toolInput) > 0 {
		if value, ok := toolInput["command"].(string); ok {
			return strings.TrimSpace(value)
		}
	}
	return FindNestedString(input, "command", "command_line", "commandLine")
}

// 📁️ExtractCommandAndCwd answers the command and the working directory it runs in; an absent
// directory stays empty rather than silently becoming the host's cwd.
func ExtractCommandAndCwd(input json.RawMessage) (string, string) {
	command := ExtractCommand(input)
	cwd := ""
	if toolInput := ExtractToolInputMap(input); len(toolInput) > 0 {
		if value, ok := toolInput["cwd"].(string); ok {
			cwd = strings.TrimSpace(value)
		}
	}
	if cwd == "" {
		cwd = FindNestedString(input, "cwd", "working_directory", "workingDirectory")
	}
	return command, cwd
}

// 🔷️ExtractToolName answers the tool name the payload names.
func ExtractToolName(input json.RawMessage) string {
	return FindNestedString(input, "tool", "tool_name", "toolName", "mcp_tool_name", "mcpToolName")
}

// 📡️ExtractHookEventName answers the native hook event name the payload names.
func ExtractHookEventName(input json.RawMessage) string {
	return FindNestedString(input, "hookEventName", "hook_event_name", "hook_event", "hookEvent", "event")
}

// 🧾️ExtractTranscript answers the transcript path the payload names.
func ExtractTranscript(input json.RawMessage) string {
	return FindNestedString(input, "transcript", "transcript_path", "transcriptPath", "log_path", "logPath")
}

// 🧠️ExtractLLM answers the model the payload names.
func ExtractLLM(input json.RawMessage) string {
	return FindNestedString(input, "llm", "model", "model_name", "modelName")
}

// 🏋️ExtractEffort answers the reasoning effort the payload names.
func ExtractEffort(input json.RawMessage) string {
	return FindNestedString(input, "effort", "reasoning_effort", "reasoningEffort")
}

func topLevelString(input json.RawMessage, keys ...string) string {
	data := decodeHookInputMap(input)
	if data == nil {
		return ""
	}
	for _, key := range keys {
		if raw, ok := data[key].(string); ok && raw != "" {
			return strings.TrimSpace(raw)
		}
	}
	return ""
}

// ▪️ExtractMessageID answers the message identifier of the turn.
func ExtractMessageID(input json.RawMessage) string {
	return topLevelString(input, "messageId", "message_id", "turnId", "turn_id", "requestId", "request_id")
}

// ▫️ExtractParentMessageID answers the message identifier of the parent turn.
func ExtractParentMessageID(input json.RawMessage) string {
	return topLevelString(input, "parentMessageId", "parent_message_id", "parentTurnId", "parent_turn_id")
}

// 🪪️ExtractSessionID answers the session identifier, falling back to the basename of the transcript path.
func ExtractSessionID(input json.RawMessage) string {
	session := FindNestedString(input, "session_id", "sessionId", "trajectory_id", "trajectoryId", "conversation_id", "conversationId", "agent_id", "agentId")
	if session != "" {
		return session
	}
	transcript := ExtractTranscript(input)
	if transcript == "" {
		return ""
	}
	base := BaseName(strings.TrimSpace(transcript))
	if index := strings.LastIndex(base, "."); index > 0 {
		return strings.TrimSpace(base[:index])
	}
	return strings.TrimSpace(base)
}

// 🪪️NormalizeParentSessionID normalises a parent hint: the literal `subagent` is a shape, not a session id.
func NormalizeParentSessionID(parent string) string { return normalizeParentSessionID(parent) }

// 👪️ExtractParent answers the parent session the payload names, at the top level, under `event` or under `native`.
func ExtractParent(input json.RawMessage) string { return extractParentFromInput(input) }

// 🔳️ResolveParentSessionID answers the parent session: the caller's hint when it names one, otherwise the payload's.
func ResolveParentSessionID(parentInfo string, input json.RawMessage) string {
	return resolveParentSessionID(parentInfo, input)
}

// 💬️ExtractChat answers the conversation the compaction event is about.
func ExtractChat(input json.RawMessage) string { return extractChatFromInput(input) }

// 📦️ExtractReport answers the report an agent-ended payload carries.
func ExtractReport(input json.RawMessage) string { return extractReportFromInput(input) }

// 🔖️ExtractCheckpointID answers the checkpoint identifier the payload names, falling back to the environment.
func ExtractCheckpointID(input json.RawMessage, environment HookEnvironment) string {
	if checkpoint := topLevelString(input, "sha", "checkpoint_sha", "checkpointSha", "hash"); checkpoint != "" {
		return checkpoint
	}
	return environment.CurrentCheckpoint()
}

// 📝️ExtractCheckpointMessage answers the checkpoint message the payload names, falling back to the environment.
func ExtractCheckpointMessage(input json.RawMessage, repoRoot string, environment HookEnvironment) string {
	if message := topLevelString(input, "message", "commit_message", "commitMessage"); message != "" {
		return message
	}
	return environment.CheckpointMessage(repoRoot)
}

// 📝️CodeEdit is what a code edit event carries.
type CodeEdit struct {
	Path string `json:"path"`
	Old  string `json:"old"`
	New  string `json:"new"`
	All  bool   `json:"all"`
}

// 📝️ExtractCodeEdit reads a code edit out of the payload, or out of the raw tool argument string.
func ExtractCodeEdit(input json.RawMessage, toolArgs string) CodeEdit {
	path, old, replacement, all := extractCodeEditFromInput(input, toolArgs)
	return CodeEdit{Path: path, Old: old, New: replacement, All: all}
}

// 🟫️ExtractTerminalCommand answers the terminal command the payload or the tool argument string carries.
func ExtractTerminalCommand(input json.RawMessage, toolArgs string) string {
	if command := ExtractCommand(input); command != "" {
		return command
	}
	args := parseToolArgs(toolArgs)
	if args == nil {
		return ""
	}
	if command, ok := args["command"].(string); ok {
		return command
	}
	return ""
}

// 💠️TerminalOutcome is what a finished terminal invocation reports.
type TerminalOutcome struct {
	Command    string `json:"command"`
	PID        string `json:"pid"`
	Terminated bool   `json:"terminated"`
	Stdout     string `json:"stdout"`
	Stderr     string `json:"stderr"`
}

// 💠️ExtractTerminalOutcome reads a finished terminal invocation out of the payload.
func ExtractTerminalOutcome(input json.RawMessage) TerminalOutcome {
	command, pid, terminated, stdout, stderr := extractTerminalEndedFromInput(input)
	return TerminalOutcome{Command: command, PID: pid, Terminated: terminated, Stdout: stdout, Stderr: stderr}
}

// 🔎️SearchReads is the web pages and file line ranges a search event touched.
type SearchReads struct {
	Pages  []string `json:"pages"`
	Ranges []string `json:"ranges"`
}

// 🔎️ExtractSearchReads reads the search coverage out of the payload, or out of the raw tool argument string.
func ExtractSearchReads(input json.RawMessage, toolArgs string) SearchReads {
	reads := SearchReads{Pages: []string{}, Ranges: []string{}}
	source := planSource(input, toolArgs)
	if source == nil {
		return reads
	}
	if url, ok := source["url"].(string); ok && url != "" {
		reads.Pages = append(reads.Pages, url)
	}
	if pages, ok := source["pages"].([]interface{}); ok {
		for _, page := range pages {
			if text, ok := page.(string); ok && (strings.HasPrefix(text, "http://") || strings.HasPrefix(text, "https://")) {
				reads.Pages = append(reads.Pages, text)
			}
		}
	}
	filePath := ""
	if raw, ok := source["file_path"].(string); ok {
		filePath = raw
	} else if raw, ok := source["filePath"].(string); ok {
		filePath = raw
	}
	if filePath == "" {
		return reads
	}
	number := func(key string) int64 {
		if raw, ok := source[key].(float64); ok {
			return int64(raw)
		}
		return 0
	}
	startLine := number("startLine")
	endLine := number("endLine")
	limit := number("limit")
	offset := int64(1)
	if _, present := source["offset"]; present {
		offset = number("offset")
	}
	switch {
	case startLine > 0:
		if endLine <= 0 {
			endLine = startLine
		}
		if startLine == endLine {
			reads.Ranges = append(reads.Ranges, fmt.Sprintf("%s#L%d", filePath, startLine))
		} else {
			reads.Ranges = append(reads.Ranges, fmt.Sprintf("%s#L%d-L%d", filePath, startLine, endLine))
		}
	case limit > 0:
		start := offset
		if start <= 0 {
			start = 1
		}
		reads.Ranges = append(reads.Ranges, fmt.Sprintf("%s#L%d-L%d", filePath, start, start+limit-1))
	default:
		reads.Ranges = append(reads.Ranges, filePath)
	}
	return reads
}

func parseToolArgs(toolArgs string) map[string]interface{} {
	if toolArgs == "" {
		return nil
	}
	var parsed map[string]interface{}
	if err := json.Unmarshal([]byte(toolArgs), &parsed); err != nil {
		return nil
	}
	return parsed
}

func planSource(input json.RawMessage, toolArgs string) map[string]interface{} {
	data := decodeHookInputMap(input)
	if data == nil {
		data = parseToolArgs(toolArgs)
	}
	if data == nil {
		return nil
	}
	raw, present := data["tool_input"]
	if !present {
		return data
	}
	toolInput, ok := raw.(map[string]interface{})
	if !ok {
		return nil
	}
	return toolInput
}

// ⚠️ToolFailure is what a payload says about a failed tool call.
type ToolFailure struct {
	Error       string
	Interrupted bool
}

func nonzeroExit(value interface{}) bool {
	switch code := value.(type) {
	case float64:
		return code != 0
	case string:
		parsed, err := strconv.ParseInt(strings.TrimSpace(code), 10, 64)
		return err == nil && parsed != 0
	}
	return false
}

// 🚨️ExtractToolFailure reads a failed tool call out of a payload: a non-zero exit code, `is_error`, `interrupted` or a top-level `error`.
func ExtractToolFailure(input json.RawMessage) (ToolFailure, bool) {
	object := decodeHookInputMap(input)
	if object == nil {
		return ToolFailure{}, false
	}
	sources := []map[string]interface{}{object}
	for _, key := range []string{"tool_response", "tool_output", "toolResponse", "toolOutput"} {
		if nested, ok := object[key].(map[string]interface{}); ok {
			sources = append(sources, nested)
		}
	}
	failed, interrupted := false, false
	for _, source := range sources {
		for _, key := range []string{"is_error", "isError"} {
			if flag, _ := source[key].(bool); flag {
				failed = true
			}
		}
		for _, key := range []string{"interrupted", "is_interrupt", "isInterrupt"} {
			if flag, _ := source[key].(bool); flag {
				interrupted, failed = true, true
			}
		}
		for _, key := range []string{"exit_code", "exitCode", "exit_status", "returncode"} {
			if value, present := source[key]; present && nonzeroExit(value) {
				failed = true
			}
		}
	}
	message := ""
	for _, source := range sources {
		for _, key := range []string{"error", "error_message", "stderr", "error_output"} {
			if text, ok := source[key].(string); ok && message == "" && strings.TrimSpace(text) != "" {
				message = strings.TrimSpace(text)
			}
		}
	}
	if text, ok := object["error"].(string); ok && strings.TrimSpace(text) != "" {
		failed = true
	}
	if message == "" {
		if text, ok := object["tool_response"].(string); ok {
			message = strings.TrimSpace(text)
		}
	}
	return ToolFailure{Error: message, Interrupted: interrupted}, failed
}

// 🙈️IsTrivialToolFailure reports a failure too trivial to nudge: a cancellation, a user-denied permission, a missing file on a read, or a failing blocker report itself.
func IsTrivialToolFailure(tool string, command string, failure ToolFailure) bool {
	message := strings.ToLower(failure.Error)
	tool = strings.ToLower(tool)
	reading := tool == "read" || tool == "read_file" || tool == "readfile" || tool == "view"
	for _, needle := range []string{"doesn't want to proceed", "does not want to proceed", "was rejected", "has been denied", "permission denied by", "denied by the user", "rejected by the user", "request interrupted", "cancelled", "canceled", "aborted by"} {
		if strings.Contains(message, needle) {
			return true
		}
	}
	if reading {
		for _, needle := range []string{"no such file", "does not exist", "not found", "enoent"} {
			if strings.Contains(message, needle) {
				return true
			}
		}
	}
	return failure.Interrupted || strings.Contains(tool, "blocker_") || strings.Contains(command, "blocker report") || strings.Contains(command, "🚧️blockers/📦️packages/🟦️typescript/📜️script.ts")
}

// 📣️ToolFailureNudge is the bilingual nudge to report a blocker; only the resolved language is written, both when none resolves.
func ToolFailureNudge(tool string, language string) string {
	if tool == "" {
		tool = "tool"
	}
	english := "Tool call failed: " + tool + ". If this failure costs you time or needs a workaround, call blocker_report (or: repo blocker report; when `repo blocker` is unknown the installed repo is older, so run `repo ./🧰️framework/🛍️products/🦑️repo/🔨️modules/🚧️blockers/📦️packages/🟦️typescript/📜️script.ts report` with the same flags) with a suggested long-term fix, then keep working. If it is the same problem as a listed blocker, call blocker_confirm instead."
	german := "Werkzeugaufruf fehlgeschlagen: " + tool + ". Kostet dich dieser Fehler Zeit oder brauchst du einen Umweg, rufe blocker_report (oder: repo blocker report; ist `repo blocker` unbekannt, ist das installierte repo älter, dann `repo ./🧰️framework/🛍️products/🦑️repo/🔨️modules/🚧️blockers/📦️packages/🟦️typescript/📜️script.ts report` mit denselben Flags) mit einem Vorschlag für die dauerhafte Lösung auf und arbeite dann weiter. Ist es dasselbe Problem wie ein aufgelisteter Blocker, nutze stattdessen blocker_confirm."
	switch language {
	case "en":
		return english
	case "de":
		return german
	}
	return english + "\n" + german
}

// 🌐️ResolveHookLanguage answers `en` or `de` from SEMIO_LANGUAGE, then the locale, or empty when none resolves.
func ResolveHookLanguage() string {
	for _, variable := range []string{"SEMIO_LANGUAGE", "LC_ALL", "LC_MESSAGES", "LANG"} {
		value := strings.ToLower(os.Getenv(variable))
		if strings.HasPrefix(value, "de") {
			return "de"
		}
		if strings.HasPrefix(value, "en") {
			return "en"
		}
	}
	return ""
}

// #endregion 🧭️PayloadReading

// #region 🗺️PlanSteps

// 🔁️HookPlanStep is one step of a plan / task list update event.
type HookPlanStep = model.HookPlanStep

// 🗺️ExtractPlanSteps reads the plan steps out of a payload: VS Code's `todoList` entries and the
// neutral `steps` entries, in that order, from `tool_input` when present.
func ExtractPlanSteps(input json.RawMessage, toolArgs string) []HookPlanStep {
	steps := []HookPlanStep{}
	source := planSource(input, toolArgs)
	if source == nil {
		return steps
	}
	if entries, ok := source["todoList"].([]interface{}); ok {
		for _, entry := range entries {
			if fields, ok := entry.(map[string]interface{}); ok {
				name, _ := fields["title"].(string)
				status, _ := fields["status"].(string)
				if name != "" {
					steps = append(steps, HookPlanStep{Name: name, Status: status})
				}
			}
		}
	}
	if entries, ok := source["steps"].([]interface{}); ok {
		for _, entry := range entries {
			if fields, ok := entry.(map[string]interface{}); ok {
				name, _ := fields["name"].(string)
				status, _ := fields["status"].(string)
				if name != "" {
					steps = append(steps, HookPlanStep{Name: name, Status: status})
				}
			}
		}
	}
	return steps
}

// 🔀️MergePlanSteps folds an incoming plan into the recorded one, keeping every lifecycle timestamp.
func MergePlanSteps(existing []model.TicketAgentPlanStep, incoming []HookPlanStep, second string) []model.TicketAgentPlanStep {
	return todos.MergeTicketAgentPlanSteps(existing, incoming, second)
}

// #endregion 🗺️PlanSteps
