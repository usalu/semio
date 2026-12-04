package main

import (
	"encoding/json"
	"fmt"
	"regexp"
	"slices"
	"sort"
	"strings"
	"unicode/utf16"
)

type FleetRemote struct {
	Mode            string          `json:"mode"`
	Execution       string          `json:"execution"`
	Verb            string          `json:"verb"`
	Capability      string          `json:"capability"`
	Seconds         int64           `json:"seconds"`
	MemoryMegabytes int64           `json:"memoryMegabytes"`
	Arguments       []FleetArgument `json:"arguments"`
}

type FleetArgument struct {
	Name    string   `json:"name"`
	Kind    string   `json:"kind"`
	Flag    string   `json:"flag"`
	Pattern string   `json:"pattern"`
	Values  []string `json:"values"`
	Min     int      `json:"min"`
	Max     *int     `json:"max"`
}

type FleetPolicy struct {
	Controls        []FleetControl        `json:"controls"`
	MaxChars        int                   `json:"maximumArgumentCharacters"`
	MaxWords        int                   `json:"maximumWords"`
	MaxPaths        int                   `json:"maximumPaths"`
	WordPattern     string                `json:"wordPattern"`
	PathPattern     string                `json:"pathPattern"`
	NamePattern     string                `json:"namePattern"`
	ListDescription map[string]Text       `json:"listDescription"`
	Note            Text                  `json:"note"`
	ReviewRequired  Text                  `json:"reviewRequired"`
	Routes          map[string]FleetRoute `json:"routes"`
	Excluded        map[string]Text       `json:"excluded"`
}

type FleetControl struct {
	Name        string   `json:"name"`
	Flag        string   `json:"flag"`
	Kind        string   `json:"type"`
	Required    bool     `json:"required"`
	Pattern     string   `json:"pattern"`
	Enum        []string `json:"enum"`
	Minimum     *int64   `json:"minimum"`
	Maximum     *int64   `json:"maximum"`
	Description Text     `json:"description"`
}

type FleetRoute struct {
	Kind      string   `json:"kind"`
	Name      string   `json:"name"`
	Summary   Text     `json:"summary"`
	Arguments []string `json:"arguments"`
	Bind      []string `json:"bind"`
}

type fleetRow struct {
	operation, subcommand string
	remote                *FleetRemote
	summary               Text
}

func fleetRows(catalogue Catalogue) []fleetRow {
	var rows []fleetRow
	for _, operation := range catalogue.Operations {
		if remote := operation.Remote; remote != nil && remote.Mode == "allowed" {
			rows = append(rows, fleetRow{operation.Name, remote.Verb, remote, operation.Summary})
		}
		for _, subcommand := range operation.Subcommands {
			if remote := subcommand.Remote; remote != nil && remote.Mode == "allowed" {
				rows = append(rows, fleetRow{operation.Name, subcommand.Name, remote, subcommand.Summary})
			}
		}
	}
	return rows
}

func deriveFleet(catalogue Catalogue, build Policy) ([]BuildTool, map[string]Text, error) {
	var tools []BuildTool
	excluded := map[string]Text{}
	if build.Fleet == nil {
		return tools, excluded, nil
	}
	if op, ok := catalogue.operation("fleet"); !ok || !slices.ContainsFunc(op.Subcommands, func(sub CatalogueSubcommand) bool { return sub.Name == "run" }) {
		return tools, excluded, nil
	}
	policy := build.Fleet
	seen := map[string]bool{}
	for _, row := range fleetRows(catalogue) {
		id := strings.TrimSpace(row.operation + " " + row.subcommand)
		if seen[id] {
			return nil, nil, fmt.Errorf("mcp: duplicate remote operation %q", id)
		}
		seen[id] = true
		if reason, ok := policy.Excluded[id]; ok {
			excluded[id] = reason
			continue
		}
		route, allowed := policy.Routes[id]
		allowed = allowed && row.remote.Execution == "command"
		for _, name := range route.Bind {
			allowed = allowed && slices.ContainsFunc(row.remote.Arguments, func(arg FleetArgument) bool { return arg.Name == name && arg.Kind == "flag" })
		}
		for _, name := range route.Arguments {
			allowed = allowed && slices.ContainsFunc(row.remote.Arguments, func(arg FleetArgument) bool { return arg.Name == name })
		}

		for _, arg := range row.remote.Arguments {
			allowed = allowed && (arg.Min == 0 || contains(route.Arguments, arg.Name))
		}
		if !allowed {
			excluded[id] = policy.ReviewRequired
			continue
		}
		tool, err := fleetTool(catalogue, build, route, row, id)
		if err != nil {
			excluded[id] = policy.ReviewRequired
			continue
		}
		tools = append(tools, tool)
	}
	return tools, excluded, nil
}

func fleetTool(catalogue Catalogue, build Policy, route FleetRoute, row fleetRow, id string) (BuildTool, error) {
	policy := build.Fleet
	kind, ok := build.Kinds[route.Kind]
	if !ok {
		return BuildTool{}, fmt.Errorf("mcp: unknown fleet tool effect %q", route.Kind)
	}
	name, title := route.Name, "repo fleet run "+id
	if name == "" {
		name = "fleet_run_" + strings.NewReplacer("-", "_", " ", "_").Replace(id)
	}
	summary := row.summary
	if len(route.Summary) > 0 {
		summary = route.Summary
	}
	annotations := policyAnnotations(kind.Annotations, nil)
	annotations.Title = title
	openWorld := true
	annotations.OpenWorldHint = &openWorld
	closed := false
	tool := BuildTool{Name: name, Title: title, Operation: "fleet", Subcommand: "run", Kind: route.Kind, Remote: id, Limits: build.Limits}
	tool.Schema = Tool{Name: name, Title: title, Description: summary.Bilingual() + "\n\nCLI: repo fleet run " + id + " --on=<worker|any>\n" + policy.Note.Bilingual() + "\nCapability: " + row.remote.Capability,
		InputSchema: Schema{Type: "object", AdditionalProperties: &closed, Properties: map[string]Schema{}}, OutputSchema: BuildResultOutputSchema(),
		Annotations: &annotations, Execution: &ToolExecution{TaskSupport: kind.TaskSupport}}
	add := func(input Input, schema Schema) error {
		if _, ok := tool.Schema.InputSchema.Properties[input.Name]; ok {
			return fmt.Errorf("mcp: duplicate fleet input %q", input.Name)
		}
		if input.Required {
			tool.Schema.InputSchema.Required = append(tool.Schema.InputSchema.Required, input.Name)
		}
		patternText := schema.Pattern
		if schema.Items != nil && input.RemoteList != "paths" {
			patternText = schema.Items.Pattern
		}
		if patternText != "" {
			pattern, err := regexp.Compile(patternText)
			if err != nil {
				return err
			}
			input.Pattern = pattern
		}
		input.Minimum, input.Maximum, input.MaxLength, input.Description = schema.Minimum, schema.Maximum, schema.MaxLength, schema.Description
		tool.Inputs = append(tool.Inputs, input)
		tool.Schema.InputSchema.Properties[input.Name] = schema
		return nil
	}
	for _, control := range policy.Controls {
		lower, upper := control.Minimum, control.Maximum
		if control.Name == "seconds" && upper != nil {
			value := min(*upper, row.remote.Seconds)
			upper = &value
		}
		if control.Name == "memory_megabytes" {
			value := row.remote.MemoryMegabytes
			lower = &value
		}
		input := Input{Name: control.Name, Flag: control.Flag, Kind: control.Kind, Items: control.Enum, Required: control.Required}
		if len(input.Items) > 0 {
			input.Kind = InputEnum
		}
		schema := Schema{Type: control.Kind, Description: control.Description.Bilingual(), Pattern: control.Pattern, Enum: control.Enum, Minimum: lower, Maximum: upper}
		if err := add(input, schema); err != nil {
			return BuildTool{}, err
		}
	}
	for _, arg := range row.remote.Arguments {
		if contains(route.Bind, arg.Name) {
			tool.Bound = append(tool.Bound, Bound{Flag: arg.Flag, Value: json.RawMessage("true")})
			continue
		}
		if !contains(route.Arguments, arg.Name) {
			continue
		}
		input := Input{Name: arg.Name, Flag: arg.Flag, Required: arg.Min != 0}
		var schema Schema
		if description, list := policy.ListDescription[arg.Kind]; list {
			pattern, maximum := policy.WordPattern, policy.MaxWords
			switch arg.Kind {
			case "paths":
				pattern, maximum = policy.PathPattern, policy.MaxPaths
			case "names":
				pattern = policy.NamePattern
			case "words":
			default:
				return BuildTool{}, fmt.Errorf("mcp: unknown fleet list kind %q", arg.Kind)
			}
			if arg.Max != nil {
				maximum = min(maximum, *arg.Max)
			}
			input.RemoteList = arg.Kind
			schema = Schema{Type: "array", Description: description.Bilingual(), MinItems: arg.Min, MaxItems: maximum,
				Items: &Schema{Type: "string", MinLength: 1, MaxLength: policy.MaxChars, Pattern: pattern}}
		} else {
			flag, known := catalogue.flag(arg.Flag, row.operation)
			if !known {
				return BuildTool{}, fmt.Errorf("mcp: fleet flag %q is unavailable", arg.Flag)
			}
			schema.Description = flag.Description.Bilingual()
			switch arg.Kind {
			case "flag":
				input.Kind, schema.Type = InputBoolean, "boolean"
			case "choice":
				input.Kind, input.Items, schema.Type, schema.Enum, schema.MaxLength = InputEnum, arg.Values, "string", arg.Values, policy.MaxChars
			case "token":
				input.Kind, schema.Type, schema.MinLength, schema.MaxLength, schema.Pattern = InputString, "string", 1, policy.MaxChars, arg.Pattern
			default:
				return BuildTool{}, fmt.Errorf("mcp: unknown fleet argument kind %q", arg.Kind)
			}
		}
		if err := add(input, schema); err != nil {
			return BuildTool{}, err
		}
	}
	for _, global := range build.Globals {
		if global.Flag != "--lang" {
			continue
		}
		flag, ok := catalogue.flag(global.Flag, "")
		if !ok {
			return BuildTool{}, fmt.Errorf("mcp: fleet language declaration missing")
		}
		choices := enumOf(flag.ValueName)
		if err := add(Input{Name: global.Input, Flag: global.Flag, Variable: global.Environment, Kind: InputEnum, Items: choices}, Schema{Type: "string", Description: global.Description.Bilingual(), Enum: choices}); err != nil {
			return BuildTool{}, err
		}
	}
	if err := add(Input{Name: build.Identity.Argument, Kind: InputString, Agent: true}, Schema{Type: "string", Description: build.Identity.Description.Bilingual(), MinLength: 1, Pattern: build.Identity.Pattern}); err != nil {
		return BuildTool{}, err
	}
	sort.Strings(tool.Schema.InputSchema.Required)
	tool.Schema.InputSchema.AnyOf = []Schema{
		{Not: &Schema{Required: []string{"headroom_megabytes"}}},
		{Properties: map[string]Schema{"worker": {Enum: []string{"any"}}}},
	}
	return tool, nil
}

func fleetPath(path string) bool {
	if strings.HasPrefix(path, "--") || strings.ContainsRune(path, '\\') {
		return false
	}
	if len(path) > 1 && path[1] == ':' && ((path[0] >= 'A' && path[0] <= 'Z') || (path[0] >= 'a' && path[0] <= 'z')) {
		return false
	}
	for _, char := range path {
		if char < 32 || char == 127 {
			return false
		}
	}
	for _, part := range strings.Split(path, "/") {
		if part == "" || part == "." || part == ".." {
			return false
		}
	}
	return true
}

func fleetList(raw json.RawMessage, input Input, schema Schema, maximum int) ([]string, error) {
	var words []string
	if err := json.Unmarshal(raw, &words); err != nil || len(words) < schema.MinItems || len(words) > schema.MaxItems {
		return nil, refuse("%s must be an array of %d to %d strings", input.Name, schema.MinItems, schema.MaxItems)
	}
	item := schema.Items
	var check func(string) bool
	if input.RemoteList == "paths" {
		check = fleetPath
	} else {
		check = input.Pattern.MatchString
	}
	for _, word := range words {
		if checkWord(word, maximum) != nil || len(utf16.Encode([]rune(word))) > item.MaxLength || !check(word) {
			if input.RemoteList == "paths" {
				return nil, refuse("%s requires checkout-relative paths", input.Name)
			}
			return nil, refuse("%s does not match %s", input.Name, item.Pattern)
		}
	}
	return words, nil
}
