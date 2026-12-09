// #region 🧲️Header

// 2026 Ueli Saluz <ueli@semio-tech.com>

// 🧭️route-contract proves the process route against the shared native entrypoint vectors and the script-argument fixture.

// #endregion 🧲️Header

package adapter

import (
	"encoding/json"
	"fmt"
	"os"
	"path/filepath"
	"reflect"
	"sort"
	"strings"

	launcher "github.com/usalu/semio/repo/launcher"
	host "semio.tech/repo/test"
)

const (
	entrypointVectors = "🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧪️tests/🧫️fixtures/🚪️entrypoint/🔣️.json"
	launcherVectors   = "🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/🧫️fixtures/🔣️.json"
)

// 📖️read decodes one repository-relative JSON document into the given value.
func read(ctx *host.Context, relative string, into any) error {
	raw, err := os.ReadFile(filepath.Join(ctx.RepoRoot, filepath.FromSlash(relative)))
	if err != nil {
		return err
	}
	return json.Unmarshal(raw, into)
}

func sorted(values []string) []string {
	copied := append([]string{}, values...)
	sort.Strings(copied)
	return copied
}

func routeVectors(ctx *host.Context) (host.Outcome, error) {
	var fixture struct {
		BuildVerbs         []string
		DashboardArguments []string
		Vectors            []struct {
			ID        string
			Argv      []string
			Kind      string
			Arguments []string
		}
	}
	if err := read(ctx, entrypointVectors, &fixture); err != nil {
		return host.Outcome{}, err
	}
	registry, err := launcher.LoadRegistry(ctx.RepoRoot)
	if err != nil {
		return host.Outcome{}, err
	}
	verbs, err := launcher.BuildVerbsAt(ctx.RepoRoot, registry)
	if err != nil {
		return host.Outcome{}, err
	}
	if !reflect.DeepEqual(sorted(fixture.BuildVerbs), sorted(verbs)) || !reflect.DeepEqual(fixture.DashboardArguments, launcher.DashboardArguments) {
		return host.Outcome{}, fmt.Errorf("the shared fixture and the operations catalogue declare different verbs: %q vs %q", fixture.BuildVerbs, verbs)
	}
	launcher.BindRoot(ctx.RepoRoot)
	rows := make([]map[string]any, 0, len(fixture.Vectors))
	for _, row := range fixture.Vectors {
		plan := launcher.PlanRoute(row.Argv)
		if plan.Kind != row.Kind || strings.Join(plan.Arguments, "\x00") != strings.Join(row.Arguments, "\x00") {
			return host.Outcome{}, fmt.Errorf("%s: got %+v want %s %q", row.ID, plan, row.Kind, row.Arguments)
		}
		rows = append(rows, map[string]any{"id": row.ID, "kind": plan.Kind, "arguments": plan.Arguments})
	}
	return host.Outcome{Projection: map[string]any{"verbs": sorted(verbs), "routes": rows}}, nil
}

func argumentsLeftAlone(ctx *host.Context) (host.Outcome, error) {
	_ = ctx
	arguments := []string{"cargo", "--store=shared", "--", "check"}
	plan := launcher.PlanRoute(arguments)
	plan.Arguments[0] = "other"
	if arguments[0] != "cargo" {
		return host.Outcome{}, fmt.Errorf("planning mutated the caller arguments")
	}
	return host.Outcome{Projection: map[string]any{"callerArguments": arguments, "kind": plan.Kind}}, nil
}

func scriptArguments(ctx *host.Context) (host.Outcome, error) {
	var fixture struct {
		ScriptArguments []struct {
			Name   string
			Args   []string
			Flags  []string
			Script *string
			Rest   []string
		}
		Launch []struct {
			Name       string
			Executable string
			Before     []string
			Flags      []string
			Script     string
			Prefix     []string
			Args       []string
			Argv       []string
		}
	}
	if err := read(ctx, launcherVectors, &fixture); err != nil {
		return host.Outcome{}, err
	}
	registry, err := launcher.LoadRegistry(ctx.RepoRoot)
	if err != nil {
		return host.Outcome{}, err
	}
	bun := registry.Runtimes["bun"]
	split := make([]map[string]any, 0, len(fixture.ScriptArguments))
	for _, row := range fixture.ScriptArguments {
		flags, script, rest, ok := launcher.ScriptArguments(bun, row.Args)
		if row.Script == nil {
			if ok {
				return host.Outcome{}, fmt.Errorf("%s: not a script", row.Name)
			}
			split = append(split, map[string]any{"name": row.Name, "script": nil})
			continue
		}
		if !ok || script != *row.Script || strings.Join(flags, "\x00") != strings.Join(row.Flags, "\x00") || strings.Join(rest, "\x00") != strings.Join(row.Rest, "\x00") {
			return host.Outcome{}, fmt.Errorf("%s: got %q %q %q", row.Name, flags, script, rest)
		}
		split = append(split, map[string]any{"name": row.Name, "flags": flags, "script": script, "rest": rest})
	}
	launches := make([]map[string]any, 0, len(fixture.Launch))
	for _, row := range fixture.Launch {
		var rt launcher.Runtime
		rt.Launch.Before = row.Before
		got := launcher.LaunchArguments(row.Executable, rt, row.Flags, row.Script, row.Prefix, row.Args)
		if strings.Join(got, "\x00") != strings.Join(row.Argv, "\x00") {
			return host.Outcome{}, fmt.Errorf("%s: %q", row.Name, got)
		}
		launches = append(launches, map[string]any{"name": row.Name, "argv": got})
	}
	return host.Outcome{Projection: map[string]any{"split": split, "launches": launches}}, nil
}

// 🌉️Adapter is the registration entry point the generated host calls.
func Adapter() *host.Adapter {
	return host.NewAdapter("go").
		Subject("route-agrees-with-the-shared-vectors", routeVectors).
		Subject("planning-leaves-arguments-alone", argumentsLeftAlone).
		Subject("script-options-map-to-runtime-flags", scriptArguments)
}
