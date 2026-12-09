// #region 🧲️Header

// 2026 Ueli Saluz <ueli@semio-tech.com>

// 🏗️entry-contract proves what the launcher starts: the exact runtime argument vector, the PATH and environment of the child, exit codes and the language rules for the texts it prints.

// #endregion 🧲️Header

package adapter

import (
	"context"
	"encoding/json"
	"fmt"
	"os"
	"path/filepath"
	"strings"

	launcher "github.com/usalu/semio/repo/launcher"
	host "semio.tech/repo/test"
)

// #region 🔖️Harness

type recorded struct {
	out, err []string
	calls    int
	exe      string
	argv     []string
	env      []string
}

type seeded struct {
	host    launcher.Host
	log     *recorded
	root    string
	exe     string
	cleanup func()
}

// 🌱️seed builds a recording host over a fresh runtime cache that holds the pinned runtime when asked to.
func seed(ctx *host.Context, env map[string]string, provisioned bool) (seeded, error) {
	cache, err := os.MkdirTemp("", "ls-")
	if err != nil {
		return seeded{}, err
	}
	env["SEMIO_RUNTIME_CACHE"] = cache
	env["SEMIO_WORKSPACE_ROOT"] = ctx.RepoRoot
	log := &recorded{}
	recording := launcher.Host{
		Env:     func(name string) string { return env[name] },
		Environ: func() []string { return []string{"PATH=/usr/bin", "HOME=/h"} },
		Stdout:  func(text string) { log.out = append(log.out, text) },
		Stderr:  func(text string) { log.err = append(log.err, text) },
		Getwd:   os.Getwd,
		System:  func(launcher.OsLocale) []string { return nil },
		Target:  func() (string, string, bool) { return "linux", "x64", false },
		HandOff: func(executable string, argv []string, environ []string) error {
			log.calls++
			log.exe, log.argv, log.env = executable, argv, environ
			return nil
		},
		Self: func() string { return "/self/bin/repo" },
	}
	registry, err := launcher.LoadRegistry(ctx.RepoRoot)
	if err != nil {
		return seeded{}, err
	}
	rt := registry.Runtimes["bun"]
	row, _ := rt.Distribution("linux", "x64", false)
	directory := filepath.Join(cache, "bun", row.Sha256)
	exe := filepath.Join(directory, rt.ExecutableName())
	if provisioned {
		if err := os.MkdirAll(directory, 0o755); err != nil {
			return seeded{}, err
		}
		if err := os.WriteFile(exe, []byte("x"), 0o755); err != nil {
			return seeded{}, err
		}
		if err := os.WriteFile(filepath.Join(directory, ".toolchain.json"), []byte(`{"archive":"`+row.Sha256+`"}`), 0o644); err != nil {
			return seeded{}, err
		}
	}
	return seeded{recording, log, ctx.RepoRoot, exe, func() { os.RemoveAll(cache) }}, nil
}

// 🧮️tokens replaces the runtime path and the repository root by stable names so a projection does not depend on the machine.
func (s seeded) tokens(values []string) []string {
	named := make([]string, len(values))
	for index, value := range values {
		value = strings.ReplaceAll(value, s.exe, "<runtime>")
		named[index] = filepath.ToSlash(strings.ReplaceAll(value, s.root, "<root>"))
	}
	return named
}

func pathOf(env []string) string {
	for _, entry := range env {
		if strings.HasPrefix(entry, "PATH=") {
			return strings.TrimPrefix(entry, "PATH=")
		}
	}
	return ""
}

func expect(ok bool, format string, values ...any) error {
	if ok {
		return nil
	}
	return fmt.Errorf(format, values...)
}

func outcome(projection any) (host.Outcome, error) {
	return host.Outcome{Projection: projection}, nil
}

// #endregion 🔖️Harness

// #region 🔖️Scenarios

func buildRoute(ctx *host.Context) (host.Outcome, error) {
	setup, err := seed(ctx, map[string]string{}, true)
	if err != nil {
		return host.Outcome{}, err
	}
	defer setup.cleanup()
	code := setup.host.Execute(context.Background(), setup.root, "build", []string{"run", "a:b", "--", "--x"})
	pathValue := pathOf(setup.log.env)
	runLine := ""
	if len(setup.log.err) == 1 {
		runLine = setup.log.err[0]
	}
	id := strings.SplitN(strings.TrimPrefix(strings.Split(runLine, " / ")[0], "Run "), ":", 2)[0]
	environ := strings.Join(setup.log.env, "\x00")
	projection := map[string]any{
		"code":              code,
		"calls":             setup.log.calls,
		"argv":              setup.tokens(setup.log.argv),
		"runtimeIsExecuted": setup.log.exe == setup.exe,
		"pathStartsWithRuntime": strings.HasPrefix(pathValue, filepath.Dir(setup.exe)+string(os.PathListSeparator)),
		"pathHasLauncher":   strings.Contains(pathValue, filepath.Join("/self", "bin")),
		"pathEndsWithSystem": strings.HasSuffix(pathValue, "/usr/bin"),
		"stdoutLines":       len(setup.log.out),
		"stderrLines":       len(setup.log.err),
		"runLineIsBilingual":   strings.Contains(runLine, " / Lauf "),
		"childReceivesRunId": strings.Contains(environ, "SEMIO_RUN_ID="+id),
		"childReceivesRunDirectory": strings.Contains(environ, "SEMIO_RUN_DIRECTORY="+filepath.Join(setup.root, ".cache", "f", "runs", id)),
	}
	if err := expect(code == 0 && setup.log.calls == 1 && projection["runtimeIsExecuted"] == true && projection["pathStartsWithRuntime"] == true && projection["pathHasLauncher"] == true && projection["pathEndsWithSystem"] == true && len(setup.log.out) == 0 && len(setup.log.err) == 1 && projection["runLineIsBilingual"] == true && projection["childReceivesRunId"] == true && projection["childReceivesRunDirectory"] == true, "build route: %v", projection); err != nil {
		return host.Outcome{}, err
	}
	return outcome(projection)
}

func scriptRoute(ctx *host.Context) (host.Outcome, error) {
	setup, err := seed(ctx, map[string]string{}, true)
	if err != nil {
		return host.Outcome{}, err
	}
	defer setup.cleanup()
	code := setup.host.Execute(context.Background(), setup.root, "script", []string{"--watch", "--cwd=sub", "./📜️script.ts", "build", "--watch"})
	argv := setup.tokens(setup.log.argv)
	want := []string{"<runtime>", "--watch", "--cwd", "sub", "./📜️script.ts", "build", "--watch"}
	if err := expect(code == 0 && strings.Join(argv, "\x00") == strings.Join(want, "\x00"), "script route: code=%d argv=%q", code, argv); err != nil {
		return host.Outcome{}, err
	}
	return outcome(map[string]any{"code": code, "argv": argv})
}

func refusals(ctx *host.Context) (host.Outcome, error) {
	german, err := seed(ctx, map[string]string{"SEMIO_LANGUAGE": "de"}, true)
	if err != nil {
		return host.Outcome{}, err
	}
	defer german.cleanup()
	entryCode := german.host.Execute(context.Background(), german.root, "nowhere", nil)
	entryText := strings.Join(german.log.err, "\n")
	english, err := seed(ctx, map[string]string{"SEMIO_LANGUAGE": "en", "SEMIO_RUNTIME": "deno"}, true)
	if err != nil {
		return host.Outcome{}, err
	}
	defer english.cleanup()
	runtimeCode := english.host.Execute(context.Background(), english.root, "build", nil)
	runtimeText := strings.Join(english.log.err, "\n")
	if err := expect(entryCode == 2 && strings.Contains(entryText, "Einstieg") && german.log.calls == 0, "unknown entry: %d %q", entryCode, entryText); err != nil {
		return host.Outcome{}, err
	}
	if err := expect(runtimeCode == 2 && strings.Contains(runtimeText, "deno") && english.log.calls == 0, "unknown runtime: %d %q", runtimeCode, runtimeText); err != nil {
		return host.Outcome{}, err
	}
	return outcome(map[string]any{"unknownEntry": map[string]any{"code": entryCode, "named": true, "started": german.log.calls}, "unknownRuntime": map[string]any{"code": runtimeCode, "named": true, "started": english.log.calls}})
}

func noLanguage(ctx *host.Context) (host.Outcome, error) {
	setup, err := seed(ctx, map[string]string{}, false)
	if err != nil {
		return host.Outcome{}, err
	}
	defer setup.cleanup()
	code := setup.host.Execute(context.Background(), setup.root, "build", []string{"preflight"})
	text := strings.Join(setup.log.err, "\n")
	english, german := strings.Contains(text, "No language selected"), strings.Contains(text, "Keine Sprache")
	if err := expect(code == 2 && setup.log.calls == 0 && english && german, "no language: %d %q", code, text); err != nil {
		return host.Outcome{}, err
	}
	return outcome(map[string]any{"code": code, "started": setup.log.calls, "english": english, "german": german})
}

func exitCode(ctx *host.Context) (host.Outcome, error) {
	setup, err := seed(ctx, map[string]string{}, true)
	if err != nil {
		return host.Outcome{}, err
	}
	defer setup.cleanup()
	setup.host.HandOff = func(string, []string, []string) error { return launcher.ExitError{Code: 7} }
	code := setup.host.Execute(context.Background(), setup.root, "build", nil)
	if err := expect(code == 7, "exit code %d", code); err != nil {
		return host.Outcome{}, err
	}
	return outcome(map[string]any{"code": code})
}

func pathFixture(ctx *host.Context) (host.Outcome, error) {
	raw, err := ctx.InputBytes("shared://🏗️entry-contract/🔣️.json")
	if err != nil {
		return host.Outcome{}, err
	}
	var fixture struct {
		Path []struct {
			Name        string
			Environ     []string
			Directories []string
			Fixed       map[string]string
			Expected    []string
		}
	}
	if err := json.Unmarshal(raw, &fixture); err != nil {
		return host.Outcome{}, err
	}
	rows := make([]map[string]any, 0, len(fixture.Path))
	for _, row := range fixture.Path {
		got := launcher.WithRuntimeOnPath(row.Environ, row.Directories, row.Fixed)
		if os.PathListSeparator == ':' {
			if err := expect(strings.Join(got, "\x00") == strings.Join(row.Expected, "\x00"), "%s: %q", row.Name, got); err != nil {
				return host.Outcome{}, err
			}
		}
		rows = append(rows, map[string]any{"name": row.Name, "count": len(got)})
	}
	return outcome(map[string]any{"rows": rows})
}

func hostGraphBuildRoute(ctx *host.Context) (host.Outcome, error) {
	first, err := seed(ctx, map[string]string{"SEMIO_BUILD_SERVICE": "require"}, true)
	if err != nil {
		return host.Outcome{}, err
	}
	defer first.cleanup()
	code := first.host.Execute(context.Background(), first.root, "build", []string{"run", "a:b", "--", "--service=literal"})
	if err := expect(code == 0 && first.log.calls == 1, "opaque arguments: code=%d calls=%d", code, first.log.calls); err != nil {
		return host.Outcome{}, err
	}
	refused := make([]map[string]any, 0, 2)
	for _, args := range [][]string{{"--service=off", "run", "a:b"}, {"run", "a:b", "--service=require"}} {
		setup, err := seed(ctx, map[string]string{}, true)
		if err != nil {
			return host.Outcome{}, err
		}
		got := setup.host.Execute(context.Background(), setup.root, "build", args)
		calls := setup.log.calls
		setup.cleanup()
		if err := expect(got == 2 && calls == 0, "args=%q code=%d calls=%d", args, got, calls); err != nil {
			return host.Outcome{}, err
		}
		refused = append(refused, map[string]any{"args": args, "code": got, "started": calls})
	}
	return outcome(map[string]any{"opaque": map[string]any{"code": code, "started": first.log.calls}, "refused": refused})
}

func buildEntryVersion(ctx *host.Context) (host.Outcome, error) {
	script := filepath.Join("🧰️framework", "🛍️products", "🦑️repo", "🔨️modules", "📚️library", "🏗️build", "🚪️door", "📜️script.ts")
	answered := make([]map[string]any, 0, 2)
	for _, flag := range []string{"--version", "-V"} {
		setup, err := seed(ctx, map[string]string{"SEMIO_LANGUAGE": "de"}, true)
		if err != nil {
			return host.Outcome{}, err
		}
		code := setup.host.Execute(context.Background(), setup.root, "script", []string{filepath.Join(setup.root, script), "repo", flag})
		text, calls := strings.Join(setup.log.out, "\n"), setup.log.calls
		setup.cleanup()
		if err := expect(code == 0 && calls == 0 && strings.Contains(text, "repo Launcher "+launcher.Version), "%s: code=%d calls=%d out=%q", flag, code, calls, text); err != nil {
			return host.Outcome{}, err
		}
		answered = append(answered, map[string]any{"flag": flag, "code": code, "started": calls, "answeredInGerman": true})
	}
	setup, err := seed(ctx, map[string]string{"SEMIO_LANGUAGE": "en"}, true)
	if err != nil {
		return host.Outcome{}, err
	}
	defer setup.cleanup()
	for _, arguments := range [][]string{{filepath.Join(setup.root, script), "repo", "--help"}, {filepath.Join(setup.root, script), "run", "--version"}, {filepath.Join(setup.root, "x.ts"), "repo", "--version"}} {
		if code := setup.host.Execute(context.Background(), setup.root, "script", arguments); code != 0 {
			return host.Outcome{}, fmt.Errorf("%q: code=%d", arguments, code)
		}
	}
	if err := expect(setup.log.calls == 3, "every other script route starts the runtime: calls=%d", setup.log.calls); err != nil {
		return host.Outcome{}, err
	}
	return outcome(map[string]any{"answered": answered, "otherRoutesStarted": setup.log.calls})
}

// #endregion 🔖️Scenarios

// #region 🔖️Registration

// 🌉️Adapter is the registration entry point the generated host calls.
func Adapter() *host.Adapter {
	return host.NewAdapter("go").
		Subject("build-route-starts-the-pinned-runtime", buildRoute).
		Subject("script-route-maps-neutral-options", scriptRoute).
		Subject("refusals-end-with-their-own-text", refusals).
		Subject("no-language-refuses-before-download", noLanguage).
		Subject("child-exit-code-passes-through", exitCode).
		Subject("child-environment-prepends-the-path", pathFixture).
		Subject("host-graph-build-route-keeps-opaque-arguments", hostGraphBuildRoute).
		Subject("build-entry-version-is-answered-by-the-launcher", buildEntryVersion)
}

// #endregion 🔖️Registration
