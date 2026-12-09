// 🛰️ Go side of the resident contract: the thin client of the resident service asked through its exported launcher API against a fake service on a unix socket, and the vectors, endpoint, eligibility, trust and key rules read from the case fixtures.
package adapter

import (
	"bufio"
	"bytes"
	"context"
	"encoding/base64"
	"encoding/hex"
	"encoding/json"
	"fmt"
	"io"
	"net"
	"os"
	"path/filepath"
	"strings"
	"sync"
	"time"

	launcher "github.com/usalu/semio/repo/launcher"
	host "semio.tech/repo/test"
)

// region 🔖️Harness

type frames = map[string]any

type scope struct {
	cleanups []func()
	failures []string
}

func (s *scope) close() {
	for index := len(s.cleanups) - 1; index >= 0; index-- {
		s.cleanups[index]()
	}
}

func (s *scope) expect(ok bool, format string, values ...any) {
	if !ok {
		s.failures = append(s.failures, fmt.Sprintf(format, values...))
	}
}

func (s *scope) finish(projection any) (host.Outcome, error) {
	if len(s.failures) > 0 {
		return host.Outcome{}, fmt.Errorf("%s", strings.Join(s.failures, "; "))
	}
	return host.Outcome{Projection: projection}, nil
}

func environment(values map[string]string) launcher.Environment {
	return func(name string) string { return values[name] }
}

func readInput(ctx *host.Context, name string, into any) error {
	raw, err := ctx.InputBytes("shared://🛰️resident-contract/" + name)
	if err != nil {
		return err
	}
	return json.Unmarshal(raw, into)
}

func shortTempBase() string {
	if len(os.TempDir()) <= 40 {
		return os.TempDir()
	}
	return "/tmp"
}

type service struct {
	root   string
	env    map[string]string
	paths  launcher.ResidentEndpoints
	frames chan frames
	reply  func(request frames, write func(frames))
	stdout *bytes.Buffer
	stderr *bytes.Buffer
}

func (s *scope) service(ctx *host.Context, serve bool) (*service, error) {
	real, err := filepath.EvalSymlinks(ctx.RepoRoot)
	if err != nil {
		return nil, err
	}
	base, err := os.MkdirTemp(shortTempBase(), "sr-")
	if err != nil {
		return nil, err
	}
	s.cleanups = append(s.cleanups, func() { os.RemoveAll(base) })
	fake := &service{root: real, env: map[string]string{"XDG_RUNTIME_DIR": base, "SEMIO_LANGUAGE": "de", "SEMIO_AGENT_SESSION_DIRECTORY": filepath.Join(base, "sessions")}, frames: make(chan frames, 32), stdout: &bytes.Buffer{}, stderr: &bytes.Buffer{}}
	fake.paths = launcher.ResidentEndpointsFor(real, environment(fake.env), launcher.ResidentPlatform(), os.Getuid(), os.TempDir())
	if err := os.MkdirAll(fake.paths.Directory, 0o700); err != nil {
		return nil, err
	}
	_ = os.Chmod(fake.paths.Directory, 0o700)
	if err := os.WriteFile(fake.paths.Key, []byte("0123456789abcdef0123456789abcdef"), 0o600); err != nil {
		return nil, err
	}
	s.cleanups = append(s.cleanups, launcher.ResidentStreams(fake.stdout, fake.stderr))
	if serve {
		listener, err := net.Listen("unix", fake.paths.Endpoint)
		if err != nil {
			return nil, err
		}
		s.cleanups = append(s.cleanups, func() { listener.Close() })
		go func() {
			for {
				connection, err := listener.Accept()
				if err != nil {
					return
				}
				go fake.handle(connection)
			}
		}()
	}
	return fake, nil
}

func (f *service) handle(connection net.Conn) {
	defer connection.Close()
	reader := bufio.NewReader(connection)
	var lock sync.Mutex
	write := func(frame frames) {
		lock.Lock()
		defer lock.Unlock()
		if frame["t"] == "close" {
			_ = connection.Close()
			return
		}
		raw, _ := json.Marshal(frame)
		_, _ = connection.Write(append(raw, '\n'))
	}
	for {
		line, err := reader.ReadBytes('\n')
		if err != nil {
			return
		}
		var frame frames
		if json.Unmarshal(line, &frame) != nil {
			return
		}
		f.frames <- frame
		if frame["t"] == "request" && f.reply != nil {
			f.reply(frame, write)
		}
	}
}

func (f *service) host() launcher.Host {
	return launcher.Host{
		Env:     environment(f.env),
		Environ: func() []string { return []string{"PATH=/usr/bin", "HOME=/h"} },
		Stdout:  func(string) {},
		Stderr:  func(text string) { f.stderr.WriteString(text + "\n") },
		Getwd:   os.Getwd,
		System:  func(launcher.OsLocale) []string { return nil },
		Target:  func() (string, string, bool) { return "linux", "x64", false },
		HandOff: func(string, []string, []string) error { return nil },
		Self:    func() string { return "/self/bin/repo" },
	}
}

func (f *service) forward(ctx context.Context, root, kind string, args ...string) (bool, int) {
	return f.host().ForwardResident(ctx, root, kind, args)
}

func (f *service) next() (frames, bool) {
	select {
	case frame := <-f.frames:
		return frame, true
	case <-time.After(3 * time.Second):
		return nil, false
	}
}

func (f *service) idle() bool {
	select {
	case <-f.frames:
		return false
	default:
		return true
	}
}

func (f *service) silent() bool {
	return f.stdout.Len() == 0 && f.stderr.Len() == 0
}

func caveatsOf(token string) ([]map[string]any, error) {
	parts := strings.Split(token, ".")
	if len(parts) != 3 {
		return nil, fmt.Errorf("token %q", token)
	}
	raw, err := base64.RawURLEncoding.DecodeString(parts[1])
	if err != nil {
		return nil, err
	}
	var payload struct {
		Caveats []map[string]any `json:"caveats"`
	}
	return payload.Caveats, json.Unmarshal(raw, &payload)
}

func waitsOf(s *scope) *[]time.Duration {
	waits := []time.Duration{}
	s.cleanups = append(s.cleanups, launcher.ResidentRestartWaits(func(wait time.Duration) { waits = append(waits, wait) }))
	return &waits
}

func strings1(values []any) []string {
	out := make([]string, len(values))
	for index, value := range values {
		out[index] = fmt.Sprint(value)
	}
	return out
}

func skippedOnWindows() (host.Outcome, bool) {
	if launcher.ResidentPlatform() == "windows" {
		return host.Outcome{Projection: map[string]any{"skipped": "windows"}}, true
	}
	return host.Outcome{}, false
}

// endregion 🔖️Harness

// region 🔖️Vectors

func vectorsMatch(ctx *host.Context) (host.Outcome, error) {
	if outcome, skipped := skippedOnWindows(); skipped {
		return outcome, nil
	}
	var vectors struct {
		Capabilities []struct {
			Key     string `json:"key"`
			ID      string `json:"id"`
			Caveats []any  `json:"caveats"`
			Token   string `json:"token"`
		} `json:"capabilities"`
		Endpoints []struct {
			Root string `json:"root"`
			ID   string `json:"id"`
		} `json:"endpoints"`
	}
	if err := readInput(ctx, "🔣️.json", &vectors); err != nil {
		return host.Outcome{}, err
	}
	s := &scope{}
	s.expect(len(vectors.Endpoints) > 0 && len(vectors.Capabilities) > 0, "fixture rows required")
	ids, tokens := []string{}, []string{}
	for _, row := range vectors.Endpoints {
		got := launcher.ResidentWorktreeID(row.Root)
		s.expect(got == row.ID, "id of %q: %s, want %s", row.Root, got, row.ID)
		ids = append(ids, got)
	}
	for _, row := range vectors.Capabilities {
		key, _ := hex.DecodeString(row.Key)
		got := launcher.ResidentMint(key, row.ID, row.Caveats)
		s.expect(got == row.Token, "token of %v: %s, want %s", row.Caveats, got, row.Token)
		tokens = append(tokens, got)
	}
	return s.finish(map[string]any{"ids": ids, "tokens": tokens})
}

func endpointShapes(*host.Context) (host.Outcome, error) {
	s := &scope{}
	a := launcher.ResidentEndpointsFor("/w/a", environment(map[string]string{"XDG_RUNTIME_DIR": "/run/user/1000"}), "linux", 1000, "/tmp")
	s.expect(a.Endpoint == "/run/user/1000/semio-repo-1000/"+launcher.ResidentWorktreeID("/w/a")+"/s", "endpoint %s", a.Endpoint)
	long := launcher.ResidentEndpointsFor("/w/a", environment(map[string]string{"XDG_RUNTIME_DIR": strings.Repeat("/x", 60)}), "linux", 1000, "/tmp")
	s.expect(len(long.Endpoint) < 104 && strings.HasPrefix(long.Endpoint, "/tmp/semio-repo-1000/"), "long endpoint %s", long.Endpoint)
	empty := launcher.ResidentEndpointsFor("/w/a", environment(map[string]string{"XDG_RUNTIME_DIR": ""}), "linux", 7, "/var/t/").Directory
	s.expect(strings.HasPrefix(empty, "/var/t/semio-repo-7/"), "empty XDG: %s", empty)
	win := launcher.ResidentEndpointsFor(`C:\w`, environment(map[string]string{}), "windows", -1, `C:\t`)
	s.expect(win.Endpoint == `\\.\pipe\semio-repo--1-`+launcher.ResidentWorktreeID(`C:\w`), "pipe %s", win.Endpoint)
	return s.finish(map[string]any{
		"perUser":      strings.Contains(a.Endpoint, "semio-repo-1000"),
		"longFallback": strings.HasPrefix(long.Endpoint, "/tmp/semio-repo-1000/"),
		"longShort":    len(long.Endpoint) < 104,
		"emptyIsUnset": strings.HasPrefix(empty, "/var/t/semio-repo-7/"),
		"pipe":         strings.HasPrefix(win.Endpoint, `\\.\pipe\semio-repo--1-`),
	})
}

func eligibilityRows(ctx *host.Context) (host.Outcome, error) {
	var fixture struct {
		Eligibility []struct {
			Args     []string `json:"args"`
			Eligible bool     `json:"eligible"`
		} `json:"eligibility"`
		Modes []struct {
			Args        []string          `json:"args"`
			Environment map[string]string `json:"environment"`
			Mode        string            `json:"mode"`
		} `json:"modes"`
		Agents []struct {
			Value    string `json:"value"`
			Fallback string `json:"fallback"`
			Agent    string `json:"agent"`
		} `json:"agents"`
	}
	if err := readInput(ctx, "eligibility.json", &fixture); err != nil {
		return host.Outcome{}, err
	}
	s := &scope{}
	agents, eligible, modes := []string{}, []bool{}, []string{}
	for _, row := range fixture.Agents {
		got := launcher.ResidentAgentID(row.Value, row.Fallback)
		s.expect(got == row.Agent, "agent(%q, %q) = %q, want %q", row.Value, row.Fallback, got, row.Agent)
		agents = append(agents, got)
	}
	for _, row := range fixture.Eligibility {
		got := launcher.ResidentEligible(row.Args)
		s.expect(got == row.Eligible, "eligible(%v) = %v", row.Args, got)
		eligible = append(eligible, got)
	}
	for _, row := range fixture.Modes {
		want := row.Mode
		if want == "invalid" {
			want = "off"
		}
		got := launcher.ResidentMode(row.Args, environment(row.Environment))
		s.expect(got == want, "mode(%v) = %s, want %s", row.Args, got, want)
		modes = append(modes, got)
	}
	return s.finish(map[string]any{"agents": agents, "eligible": eligible, "modes": modes})
}

// endregion 🔖️Vectors

// region 🔖️Service

func servedStreams(ctx *host.Context) (host.Outcome, error) {
	if outcome, skipped := skippedOnWindows(); skipped {
		return outcome, nil
	}
	s := &scope{}
	defer s.close()
	fake, err := s.service(ctx, true)
	if err != nil {
		return host.Outcome{}, err
	}
	fake.env["SEMIO_BUILD_TOOL"] = "bazel"
	fake.reply = func(_ frames, write func(frames)) {
		write(frames{"t": "accepted", "id": 1, "queue": 0})
		write(frames{"t": "output", "id": 1, "stream": "stdout", "text": "ran a:build\n"})
		write(frames{"t": "output", "id": 1, "stream": "stderr", "text": "warn äö😀\n"})
		write(frames{"t": "result", "id": 1, "exit": 3, "served": "executed", "timing": frames{}})
	}
	handled, code := fake.forward(context.Background(), ctx.RepoRoot, "build", "run", "a:build", "--output=stream")
	s.expect(handled && code == 3, "handled=%v code=%d", handled, code)
	hello, first := fake.next()
	request, second := fake.next()
	if !first || !second {
		return host.Outcome{}, fmt.Errorf("no frame")
	}
	s.expect(hello["t"] == "hello" && request["t"] == "request", "frames %v %v", hello, request)
	languages, _ := hello["languages"].([]any)
	s.expect(len(languages) > 1 && languages[0] == "de" && languages[1] == "en", "languages %v", languages)
	args, _ := request["args"].([]any)
	s.expect(request["command"] == "run" && len(args) == 1 && args[0] == "a:build", "request %v", request)
	environmentOf, _ := request["env"].(map[string]any)
	s.expect(environmentOf["SEMIO_BUILD_TOOL"] == "bazel", "bound environment %v", environmentOf)
	capability, _ := hello["cap"].(string)
	s.expect(strings.HasPrefix(capability, "v1."), "capability %v", hello["cap"])
	client, _ := hello["client"].(map[string]any)
	s.expect(client["lane"] == "default", "lane %v", client["lane"])
	caveats, err := caveatsOf(capability)
	if err != nil {
		return host.Outcome{}, err
	}
	s.expect(len(caveats) == 4 && caveats[2]["k"] == "worktree" && caveats[2]["v"] == launcher.ResidentWorktreeID(fake.root) && caveats[3]["k"] == "agent" && caveats[3]["v"] == "default", "caveats %v", caveats)
	s.expect(fake.stdout.String() == "ran a:build\n" && fake.stderr.String() == "warn äö😀\n", "streams %q %q", fake.stdout.String(), fake.stderr.String())
	return s.finish(map[string]any{
		"handled": handled, "code": code, "order": []string{fmt.Sprint(hello["t"]), fmt.Sprint(request["t"])},
		"languages": strings1(languages), "command": request["command"], "args": strings1(args),
		"tool": environmentOf["SEMIO_BUILD_TOOL"], "lane": client["lane"], "caveatKinds": len(caveats),
		"stdout": fake.stdout.String(), "stderr": fake.stderr.String(),
	})
}

func identityAndIssuedToken(ctx *host.Context) (host.Outcome, error) {
	if outcome, skipped := skippedOnWindows(); skipped {
		return outcome, nil
	}
	s := &scope{}
	defer s.close()
	fake, err := s.service(ctx, true)
	if err != nil {
		return host.Outcome{}, err
	}
	root := ctx.RepoRoot
	address, err := launcher.ResidentSessionAddress(root, environment(fake.env))
	if err != nil {
		return host.Outcome{}, err
	}
	tree, _, _ := strings.Cut(address, ".")
	dir := filepath.Join(fake.env["SEMIO_AGENT_SESSION_DIRECTORY"], tree)
	if err := os.MkdirAll(dir, 0o700); err != nil {
		return host.Outcome{}, err
	}
	var fixture struct {
		Session  map[string]any `json:"session"`
		Issued   string         `json:"issued"`
		Explicit string         `json:"explicit"`
		Cases    []struct {
			Name     string `json:"name"`
			File     string `json:"file"`
			Override string `json:"override"`
			Address  string `json:"address"`
			Expected string `json:"expected"`
			Closed   bool   `json:"closed"`
			Local    bool   `json:"local"`
		} `json:"cases"`
	}
	if err := readInput(ctx, "identity.json", &fixture); err != nil {
		return host.Outcome{}, err
	}
	fixture.Session["worktree"] = tree
	credential, record, target := filepath.Join(dir, "a1.token"), filepath.Join(dir, "a1.json"), filepath.Join(dir, "target")
	if err := os.WriteFile(target, []byte(fixture.Issued), 0o600); err != nil {
		return host.Outcome{}, err
	}
	fake.reply = func(_ frames, write func(frames)) {
		write(frames{"t": "result", "id": 1, "exit": 0})
	}
	rows := []map[string]any{}
	for _, row := range fixture.Cases {
		_ = os.Remove(credential)
		_ = os.Remove(record)
		scoped, _ := fixture.Session["capability"].(map[string]any)
		if row.Local {
			delete(scoped, "expiresAtMs")
		}
		if !row.Closed {
			data, _ := json.Marshal(fixture.Session)
			if err := os.WriteFile(record, data, 0o600); err != nil {
				return host.Outcome{}, err
			}
		}
		switch row.File {
		case "issued":
			err = os.WriteFile(credential, []byte(fixture.Issued), 0o600)
		case "public":
			err = os.WriteFile(credential, []byte(fixture.Issued), 0o644)
		case "symlink":
			err = os.Symlink(target, credential)
		}
		if err != nil {
			return host.Outcome{}, err
		}
		session := tree + ".a1"
		if row.Address != "" {
			session = row.Address
		}
		fake.env["SEMIO_AGENT_SESSION"] = session
		delete(fake.env, "SEMIO_SERVICE_TOKEN")
		if row.Override == "explicit" {
			fake.env["SEMIO_SERVICE_TOKEN"] = fixture.Explicit
		}
		fake.stderr.Reset()
		handled, exit := fake.forward(context.Background(), root, "build", "run", "fixture:build")
		if row.Expected == "refuse" {
			s.expect(handled && exit == 1 && fake.stderr.String() == "Die Zugangsdaten der Agentensitzung sind nicht verfügbar.\n", "%s: identity refusal missing", row.Name)
			s.expect(fake.idle(), "%s: transport disclosed a rejected credential", row.Name)
			rows = append(rows, map[string]any{"name": row.Name, "outcome": "refused", "exit": exit})
			continue
		}
		s.expect(handled && exit == 0, "%s: identity was rejected", row.Name)
		hello, first := fake.next()
		request, second := fake.next()
		if !first || !second {
			s.expect(false, "%s: no frame", row.Name)
			continue
		}
		client, _ := hello["client"].(map[string]any)
		environmentOf, _ := request["env"].(map[string]any)
		s.expect(client["lane"] == "delegate-1" && environmentOf["SEMIO_AGENT_SESSION"] == session, "%s: session identity not propagated", row.Name)
		_, leaked := environmentOf["SEMIO_SERVICE_TOKEN"]
		s.expect(!leaked, "%s: credential was passed to the build", row.Name)
		token, _ := hello["cap"].(string)
		switch row.Expected {
		case "issued":
			s.expect(token == fixture.Issued, "%s: issued credential was replaced", row.Name)
		case "explicit":
			s.expect(token == fixture.Explicit, "%s: explicit credential was replaced", row.Name)
		case "mint":
			caveats, err := caveatsOf(token)
			s.expect(err == nil && len(caveats) > 3 && caveats[3]["v"] == "delegate-1", "%s: local credential has wrong lane", row.Name)
		}
		rows = append(rows, map[string]any{"name": row.Name, "outcome": row.Expected, "exit": exit, "lane": client["lane"]})
	}
	fake.reply = func(_ frames, write func(frames)) {
		write(frames{"t": "refused", "id": 1, "code": "capability", "retry": "never", "message": map[string]string{"de": "Sitzung widerrufen."}})
	}
	if err := os.WriteFile(credential, []byte(fixture.Issued), 0o600); err != nil {
		return host.Outcome{}, err
	}
	fake.stderr.Reset()
	handled, exit := fake.forward(context.Background(), root, "build", "run", "fixture:build")
	s.expect(handled && exit == 1 && fake.stderr.String() == "Sitzung widerrufen.\n", "revocation must be terminal")
	return s.finish(map[string]any{"rows": rows, "revocation": map[string]any{"handled": handled, "exit": exit, "stderr": fake.stderr.String()}})
}

func fallsBackSilently(ctx *host.Context) (host.Outcome, error) {
	if outcome, skipped := skippedOnWindows(); skipped {
		return outcome, nil
	}
	s := &scope{}
	defer s.close()
	results := map[string]any{}
	run := func(fake *service, mode string, args ...string) (bool, int) {
		if mode != "" {
			fake.env["SEMIO_BUILD_SERVICE"] = mode
		}
		return fake.forward(context.Background(), ctx.RepoRoot, "build", args...)
	}
	silent := func(name string, fake *service, handled bool, code int) {
		s.expect(!handled && code == 0 && fake.silent(), "%s: handled=%v code=%d out=%q err=%q", name, handled, code, fake.stdout.String(), fake.stderr.String())
		results[name] = !handled && code == 0 && fake.silent()
	}
	none, err := s.service(ctx, false)
	if err != nil {
		return host.Outcome{}, err
	}
	handled, code := run(none, "", "run", "a:build")
	silent("no-service", none, handled, code)
	listening, err := s.service(ctx, true)
	if err != nil {
		return host.Outcome{}, err
	}
	handled, code = run(listening, "off", "run", "a:build")
	silent("mode-off", listening, handled, code)
	handled, code = run(listening, "auto", "run", "a:build", "--skip-cache")
	silent("ineligible", listening, handled, code)
	listening.env["SEMIO_LANGUAGE"] = "fr"
	handled, code = run(listening, "auto", "run", "a:build")
	silent("unresolvable-language", listening, handled, code)
	listening.env["SEMIO_LANGUAGE"] = "de"
	listening.reply = func(_ frames, write func(frames)) {
		write(frames{"t": "refused", "id": 1, "code": "environment", "message": frames{"en": "x", "de": "y"}, "retry": "fallback"})
	}
	handled, code = run(listening, "auto", "run", "a:build")
	silent("refused-with-fallback", listening, handled, code)
	_ = os.Chmod(listening.paths.Directory, 0o755)
	handled, code = run(listening, "auto", "run", "a:build")
	silent("directory-open-to-others", listening, handled, code)
	_ = os.Chmod(listening.paths.Directory, 0o700)
	_ = os.Remove(listening.paths.Key)
	handled, code = run(listening, "auto", "run", "a:build")
	silent("no-key", listening, handled, code)
	return s.finish(results)
}

func requireAndBusy(ctx *host.Context) (host.Outcome, error) {
	if outcome, skipped := skippedOnWindows(); skipped {
		return outcome, nil
	}
	s := &scope{}
	defer s.close()
	results := map[string]any{}
	for language, want := range map[string]string{"en": "no resident service answered", "de": "kein residenter Dienst"} {
		fake, err := s.service(ctx, false)
		if err != nil {
			return host.Outcome{}, err
		}
		fake.env["SEMIO_LANGUAGE"] = language
		fake.env["SEMIO_BUILD_SERVICE"] = "require"
		handled, code := fake.forward(context.Background(), ctx.RepoRoot, "build", "run", "a:build")
		s.expect(handled && code == 1 && strings.Contains(fake.stderr.String(), want), "%s: handled=%v code=%d stderr=%q", language, handled, code, fake.stderr.String())
		results["require-"+language] = map[string]any{"handled": handled, "code": code}
	}
	unresolved, err := s.service(ctx, false)
	if err != nil {
		return host.Outcome{}, err
	}
	unresolved.env["SEMIO_LANGUAGE"] = "fr"
	unresolved.env["SEMIO_BUILD_SERVICE"] = "require"
	handled, code := unresolved.forward(context.Background(), ctx.RepoRoot, "build", "run", "a:build")
	s.expect(handled && code == 1 && strings.Contains(unresolved.stderr.String(), "no resident service answered") && strings.Contains(unresolved.stderr.String(), "kein residenter Dienst"), "unresolved language must be refused in every supported language: handled=%v code=%d stderr=%q", handled, code, unresolved.stderr.String())
	results["require-unresolved"] = map[string]any{"handled": handled, "code": code}
	fake, err := s.service(ctx, true)
	if err != nil {
		return host.Outcome{}, err
	}
	fake.reply = func(_ frames, write func(frames)) {
		write(frames{"t": "refused", "id": 1, "code": "busy", "message": frames{"en": "busy now", "de": "gerade ausgelastet"}, "retry": "later"})
	}
	waits := waitsOf(s)
	handled, code = fake.forward(context.Background(), ctx.RepoRoot, "build", "run", "a:build")
	s.expect(handled && code == 75 && strings.Contains(fake.stderr.String(), "gerade ausgelastet"), "busy: handled=%v code=%d stderr=%q", handled, code, fake.stderr.String())
	want := []time.Duration{250 * time.Millisecond, time.Second, 4 * time.Second, 12 * time.Second, 30 * time.Second, 30 * time.Second}
	s.expect(fmt.Sprint(*waits) == fmt.Sprint(want), "a busy service is asked again six times with the shared waits: got %v want %v", *waits, want)
	s.expect(strings.Count(fake.stderr.String(), "Warte 250 ms, dann erneute Anfrage (1 von 6)") == 1 && strings.Contains(fake.stderr.String(), "Waiting 30000 ms, then asking again (6 of 6)"), "every restart is announced in both languages, preferred first: %q", fake.stderr.String())
	milliseconds := []int64{}
	for _, wait := range *waits {
		milliseconds = append(milliseconds, wait.Milliseconds())
	}
	results["busy"] = map[string]any{"handled": handled, "code": code, "waitsMs": milliseconds, "announcedFirst": strings.Count(fake.stderr.String(), "Warte 250 ms, dann erneute Anfrage (1 von 6)")}
	return s.finish(results)
}

func busyAskedAgain(ctx *host.Context) (host.Outcome, error) {
	if outcome, skipped := skippedOnWindows(); skipped {
		return outcome, nil
	}
	s := &scope{}
	defer s.close()
	waits := waitsOf(s)
	fake, err := s.service(ctx, true)
	if err != nil {
		return host.Outcome{}, err
	}
	asked := 0
	fake.reply = func(_ frames, write func(frames)) {
		asked++
		if asked < 3 {
			write(frames{"t": "refused", "id": 1, "code": "busy", "message": frames{"en": "busy now", "de": "gerade ausgelastet"}, "retry": "later"})
			return
		}
		write(frames{"t": "accepted", "id": 1})
		write(frames{"t": "result", "id": 1, "exit": 0})
	}
	handled, code := fake.forward(context.Background(), ctx.RepoRoot, "build", "run", "a:build")
	s.expect(handled && code == 0 && asked == 3 && len(*waits) == 2, "handled=%v code=%d asked=%d waits=%v stderr=%q", handled, code, asked, *waits, fake.stderr.String())
	answered := map[string]any{"handled": handled, "code": code, "asked": asked, "waits": len(*waits)}
	cancelled, stop := context.WithCancel(context.Background())
	stop()
	handled, code = fake.forward(cancelled, ctx.RepoRoot, "build", "run", "a:build")
	s.expect(handled && code == 130, "a cancelled caller stops asking: handled=%v code=%d", handled, code)
	return s.finish(map[string]any{"answered": answered, "cancelled": map[string]any{"handled": handled, "code": code}})
}

func lostAfterAcceptance(ctx *host.Context) (host.Outcome, error) {
	if outcome, skipped := skippedOnWindows(); skipped {
		return outcome, nil
	}
	s := &scope{}
	defer s.close()
	fake, err := s.service(ctx, true)
	if err != nil {
		return host.Outcome{}, err
	}
	fake.reply = func(_ frames, write func(frames)) {
		write(frames{"t": "accepted", "id": 1, "queue": 0})
		write(frames{"t": "output", "id": 1, "stream": "stdout", "text": "half"})
		write(frames{"t": "close"})
	}
	handled, code := fake.forward(context.Background(), ctx.RepoRoot, "build", "run", "a:build")
	s.expect(handled && code == 70 && fake.stdout.String() == "half", "handled=%v code=%d out=%q", handled, code, fake.stdout.String())
	return s.finish(map[string]any{"handled": handled, "code": code, "stdout": fake.stdout.String()})
}

func correlatedReplies(ctx *host.Context) (host.Outcome, error) {
	if outcome, skipped := skippedOnWindows(); skipped {
		return outcome, nil
	}
	s := &scope{}
	defer s.close()
	fake, err := s.service(ctx, true)
	if err != nil {
		return host.Outcome{}, err
	}
	fake.reply = func(_ frames, write func(frames)) {
		write(frames{"t": "output", "id": 9, "text": "foreign"})
		write(frames{"t": "result", "id": 9, "exit": 4})
		write(frames{"t": "accepted", "id": 1})
		write(frames{"t": "refused", "id": 1, "retry": "fallback", "code": "down"})
	}
	handled, code := fake.forward(context.Background(), ctx.RepoRoot, "build", "run", "a:build")
	s.expect(handled && code == 70 && fake.stdout.Len() == 0, "handled=%v code=%d out=%q", handled, code, fake.stdout.String())
	return s.finish(map[string]any{"handled": handled, "code": code, "stdout": fake.stdout.String()})
}

func leavesOtherRoutesAlone(ctx *host.Context) (host.Outcome, error) {
	if outcome, skipped := skippedOnWindows(); skipped {
		return outcome, nil
	}
	s := &scope{}
	defer s.close()
	fake, err := s.service(ctx, true)
	if err != nil {
		return host.Outcome{}, err
	}
	forwarded := map[string]bool{}
	for _, kind := range []string{"workspace", "script", "mcp"} {
		handled, _ := fake.forward(context.Background(), ctx.RepoRoot, kind, "run", "a:build")
		s.expect(!handled, "%s was forwarded", kind)
		forwarded[kind] = handled
	}
	return s.finish(forwarded)
}

func realServiceAnswers(ctx *host.Context) (host.Outcome, error) {
	root, base := os.Getenv("SEMIO_RESIDENT_SERVICE_ROOT"), os.Getenv("XDG_RUNTIME_DIR")
	if root == "" || base == "" || launcher.ResidentPlatform() == "windows" {
		return host.Outcome{Projection: map[string]any{"service": "absent"}}, nil
	}
	s := &scope{}
	defer s.close()
	fake := &service{env: map[string]string{"XDG_RUNTIME_DIR": base, "SEMIO_LANGUAGE": "en"}, frames: make(chan frames, 32), stdout: &bytes.Buffer{}, stderr: &bytes.Buffer{}}
	var out bytes.Buffer
	s.cleanups = append(s.cleanups, launcher.ResidentStreams(io.Writer(&out), fake.stderr))
	target := os.Getenv("SEMIO_RESIDENT_SERVICE_TARGET")
	if target == "" {
		target = "p1499:build"
	}
	handled, code := fake.forward(context.Background(), root, "build", "run", target)
	s.expect(handled && code == 0 && out.Len() > 0, "handled=%v code=%d out=%q", handled, code, out.String())
	return s.finish(map[string]any{"service": "present", "handled": handled, "code": code, "answered": out.Len() > 0})
}

// endregion 🔖️Service

// region 🔖️Trust

func trustedDirectory(*host.Context) (host.Outcome, error) {
	if outcome, skipped := skippedOnWindows(); skipped {
		return outcome, nil
	}
	root, err := os.MkdirTemp(shortTempBase(), "st-")
	if err != nil {
		return host.Outcome{}, err
	}
	defer os.RemoveAll(root)
	s := &scope{}
	build := func(name string, parent, leaf os.FileMode) string {
		directory := filepath.Join(root, name, "id")
		_ = os.MkdirAll(directory, 0o700)
		_ = os.Chmod(filepath.Dir(directory), parent)
		_ = os.Chmod(directory, leaf)
		return directory
	}
	verdicts := map[string]bool{}
	verdicts["private"] = launcher.ResidentTrusted(build("private", 0o700, 0o700))
	verdicts["readable-parent"] = launcher.ResidentTrusted(build("readable-parent", 0o755, 0o700))
	s.expect(verdicts["private"], "a private leaf under a private parent must be trusted")
	s.expect(verdicts["readable-parent"], "a parent others may only read must be trusted")
	for name, row := range map[string][2]os.FileMode{"world-writable-parent": {0o777, 0o700}, "group-writable-parent": {0o770, 0o700}, "open-leaf": {0o700, 0o755}} {
		verdicts[name] = launcher.ResidentTrusted(build(name, row[0], row[1]))
		s.expect(!verdicts[name], "%s must be refused", name)
	}
	target := build("target", 0o700, 0o700)
	link := filepath.Join(root, "link")
	if err := os.Symlink(filepath.Dir(target), link); err != nil {
		return host.Outcome{}, err
	}
	verdicts["link-parent"] = launcher.ResidentTrusted(filepath.Join(link, "id"))
	verdicts["link-leaf"] = launcher.ResidentTrusted(link)
	verdicts["missing"] = launcher.ResidentTrusted(filepath.Join(root, "absent", "id"))
	s.expect(!verdicts["link-parent"], "a link in place of the parent must be refused")
	s.expect(!verdicts["link-leaf"], "a link in place of the leaf must be refused")
	s.expect(!verdicts["missing"], "a missing directory must be refused")
	return s.finish(verdicts)
}

func privateKeyAuthority(ctx *host.Context) (host.Outcome, error) {
	var cases []struct {
		Name          string      `json:"name"`
		Kind          string      `json:"kind"`
		Bytes         int         `json:"bytes"`
		Mode          os.FileMode `json:"mode"`
		DirectoryMode os.FileMode `json:"directoryMode"`
		Accepted      bool        `json:"accepted"`
		Posix         bool        `json:"posix"`
	}
	if err := readInput(ctx, "root-key.json", &cases); err != nil {
		return host.Outcome{}, err
	}
	s := &scope{}
	verdicts := map[string]bool{}
	for _, row := range cases {
		if row.Posix && launcher.ResidentPlatform() == "windows" {
			verdicts[row.Name] = row.Accepted
			continue
		}
		root, err := os.MkdirTemp(shortTempBase(), "sk-")
		if err != nil {
			return host.Outcome{}, err
		}
		directory := filepath.Join(root, "authority")
		physical := directory
		if row.Kind == "symlinkDirectory" {
			physical = filepath.Join(root, "physical")
		}
		if err := os.Mkdir(physical, 0o700); err != nil {
			os.RemoveAll(root)
			return host.Outcome{}, err
		}
		if row.Kind == "symlinkDirectory" {
			if err := os.Symlink(physical, directory); err != nil {
				os.RemoveAll(root)
				return host.Outcome{}, err
			}
		}
		if row.DirectoryMode != 0 {
			_ = os.Chmod(directory, row.DirectoryMode)
		}
		key := filepath.Join(directory, "key")
		data := bytes.Repeat([]byte{90}, row.Bytes)
		switch row.Kind {
		case "missing":
		case "directory":
			_ = os.Mkdir(key, 0o700)
		case "symlink":
			target := filepath.Join(directory, "target")
			_ = os.WriteFile(target, bytes.Repeat([]byte{90}, 32), 0o600)
			_ = os.Symlink(target, key)
		default:
			_ = os.WriteFile(key, data, row.Mode)
			_ = os.Chmod(key, row.Mode)
		}
		opened, err := launcher.ReadResidentKey(key)
		if row.Accepted {
			s.expect(err == nil && bytes.Equal(opened, data), "%s: valid root key was rejected", row.Name)
		} else {
			s.expect(err != nil, "%s: unsafe root key was accepted", row.Name)
		}
		verdicts[row.Name] = err == nil
		_ = os.Chmod(directory, 0o700)
		os.RemoveAll(root)
	}
	return s.finish(verdicts)
}

// endregion 🔖️Trust

// region 🔖️Registration

// 🌉️Adapter is the registration entry point the generated host calls.
func Adapter() *host.Adapter {
	return host.NewAdapter("go").
		Subject("worktree-id-and-capability-vectors", vectorsMatch).
		Subject("endpoint-shapes", endpointShapes).
		Subject("eligibility-mode-and-agent-rows", eligibilityRows).
		Subject("served-request-streams-answer", servedStreams).
		Subject("agent-identity-and-issued-token", identityAndIssuedToken).
		Subject("anything-else-steps-aside-silently", fallsBackSilently).
		Subject("require-refuses-and-busy-exits-75", requireAndBusy).
		Subject("busy-service-is-asked-again", busyAskedAgain).
		Subject("service-lost-after-acceptance", lostAfterAcceptance).
		Subject("correlated-replies-only", correlatedReplies).
		Subject("only-build-routes-are-forwarded", leavesOtherRoutesAlone).
		Subject("real-service-answers", realServiceAnswers).
		Subject("runtime-directory-trust", trustedDirectory).
		Subject("private-key-authority", privateKeyAuthority)
}

// endregion 🔖️Registration
