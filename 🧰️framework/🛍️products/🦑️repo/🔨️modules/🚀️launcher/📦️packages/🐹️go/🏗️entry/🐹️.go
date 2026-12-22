// #region 🧲️Header

// 2026 Ueli Saluz <ueli@semio-tech.com>

// 🏗️entry plans the process route of one repo command and starts the implementation: build verbs, the OS workspace, and plain scripts all run through the registry's runtime.

// #endregion 🧲️Header

package launcher

import (
	"bytes"
	"context"
	"encoding/json"
	"errors"
	"os"
	"os/exec"
	"os/signal"
	"path/filepath"
	"runtime"
	"slices"
	"strings"
	"sync"
	"time"
)

// #region 🏗️Entry

// 🩹️RepairCommand is the command that publishes the dependency generations of the checkout again; the operations it belongs to never wait on the namespace they repair.
const RepairCommand = "repo dependencies sync --all"

// 🧭️Plan is the process route of one argument vector: its kind and the unchanged arguments the route receives.
type Plan struct {
	Kind      string
	Arguments []string
}

// 🏗️BuildVerbsAt reads the verbs that enter the owned build implementation from the neutral operations catalogue named by the registry, so no verb list is kept by hand.
func BuildVerbsAt(root string, registry *Registry) ([]string, error) {
	raw, err := os.ReadFile(filepath.Join(root, filepath.FromSlash(registry.Routing.Catalogue)))
	if err != nil {
		return nil, err
	}
	var catalogue struct {
		Operations []struct {
			Name string `json:"name"`
		} `json:"operations"`
	}
	if err := json.Unmarshal(raw, &catalogue); err != nil {
		return nil, err
	}
	verbs := make([]string, 0, len(catalogue.Operations))
	for _, operation := range catalogue.Operations {
		verbs = append(verbs, operation.Name)
	}
	return verbs, nil
}

// 🩹️OperationsWithoutDependencies reads the build operations the neutral catalogue declares with `requires: none`: they install, repair and report the dependency namespace itself, so its state never blocks them.
func OperationsWithoutDependencies(root string, registry *Registry) map[string]bool {
	raw, err := os.ReadFile(filepath.Join(root, filepath.FromSlash(registry.Routing.Catalogue)))
	if err != nil {
		return nil
	}
	var catalogue struct {
		Operations []struct {
			Name     string `json:"name"`
			Requires string `json:"requires"`
		} `json:"operations"`
	}
	if json.Unmarshal(raw, &catalogue) != nil {
		return nil
	}
	known := make(map[string]bool, len(catalogue.Operations))
	for _, operation := range catalogue.Operations {
		known[operation.Name] = operation.Requires == "none"
	}
	return known
}

// 🩹️NamedOperation answers the build operation the arguments start and whether it needs no dependencies; an argument vector without a known operation answers false, so the namespace gate stays in force.
func NamedOperation(operations map[string]bool, args []string) (string, bool) {
	for _, word := range args {
		if word == "--" {
			break
		}
		if free, known := operations[word]; known {
			return word, free
		}
	}
	return "", false
}

// 🗺️FleetEntryPath is the declaration of the fleet entry directory. It lies outside the runtime registry, which every installed launcher decodes strictly.
const FleetEntryPath = "🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/🥾️fleet-entry/🔣️.json"

// 🛖️UserDirectory is one per-account directory of an operating system: below the directory the environment variable names, or else below the fallback in the home directory.
type UserDirectory struct {
	Environment string   `json:"environment"`
	Fallback    []string `json:"fallback"`
	Path        []string `json:"path"`
}

// 🥾️FleetEntry declares the directory whose scripts need nothing from the dependency namespace; the environment variable replaces the whole directory. See [boot program](../../../../🤝️shared-worktree/🔁️replica/🥾️entry/🟨️.mjs).
type FleetEntry struct {
	Schema      string                   `json:"$schema"`
	Version     int                      `json:"version"`
	Name        Text                     `json:"name"`
	Description Text                     `json:"description"`
	Environment string                   `json:"environment"`
	Directories map[string]UserDirectory `json:"directories"`
}

// 🎒️LoadFleetEntry reads the declaration of the checkout strictly; any deviation is an error, so that nothing passes the namespace gate on a doubtful declaration.
func LoadFleetEntry(root string, languages []string) (FleetEntry, error) {
	var entry FleetEntry
	raw, err := os.ReadFile(filepath.Join(root, filepath.FromSlash(FleetEntryPath)))
	if err != nil {
		return entry, err
	}
	decoder := json.NewDecoder(bytes.NewReader(raw))
	decoder.DisallowUnknownFields()
	if err := decoder.Decode(&entry); err != nil {
		return FleetEntry{}, err
	}
	if !entry.complete(languages) {
		return FleetEntry{}, errors.New("incomplete fleet entry declaration / unvollständige Deklaration des Flotteneinstiegs")
	}
	return entry, nil
}

func (f FleetEntry) complete(languages []string) bool {
	for _, language := range languages {
		if f.Name[language] == "" || f.Description[language] == "" {
			return false
		}
	}
	for _, platform := range []string{"darwin", "linux", "win32"} {
		directory := f.Directories[platform]
		if len(directory.Fallback) == 0 || len(directory.Path) == 0 {
			return false
		}
		for _, name := range slices.Concat(directory.Fallback, directory.Path) {
			if name == "" || name == "." || name == ".." || strings.ContainsAny(name, `/\`) {
				return false
			}
		}
	}
	return f.Version == 1 && f.Environment != ""
}

// 📂️Directory answers where the declared directory lies for the platform and environment, or false when neither names an absolute one.
func (f FleetEntry) Directory(platform string, env Environment) (string, bool) {
	directory := env(f.Environment)
	if directory == "" {
		declared, known := f.Directories[platform]
		if !known {
			declared = f.Directories["linux"]
		}
		base := ""
		if declared.Environment != "" {
			base = env(declared.Environment)
		}
		if base == "" {
			home := env("HOME")
			if platform == "win32" {
				home = env("USERPROFILE")
			}
			if home == "" {
				return "", false
			}
			base = filepath.Join(append([]string{home}, declared.Fallback...)...)
		}
		directory = filepath.Join(append([]string{base}, declared.Path...)...)
	}
	if !filepath.IsAbs(directory) {
		return "", false
	}
	return filepath.Clean(directory), true
}

// 🔒️Holds answers whether the script is a plain file lying directly in the declared directory. Only an absolute path that is already clean counts, because the operating system resolves `..` after a link differently than the text does, and a link in the directory may lead anywhere.
func (f FleetEntry) Holds(platform string, env Environment, script string) bool {
	directory, known := f.Directory(platform, env)
	spelled := filepath.FromSlash(script)
	return known && filepath.IsAbs(spelled) && filepath.Clean(spelled) == spelled && filepath.Dir(spelled) == directory && isPlainFile(spelled)
}

var (
	verbsLock    sync.Mutex
	verbsDone    bool
	verbsFound   []string
	verbsRoot    string
	aliasesFound []buildAlias
)

type buildAlias struct {
	Command          string   `json:"command"`
	Operation        string   `json:"operation"`
	Insert           []string `json:"insert"`
	LauncherPathOperands bool `json:"launcherPathOperands"`
	LauncherAnyOf    []string `json:"launcherAnyOf"`
}

func readBuildAliases(root string, registry *Registry) []buildAlias {
	entry, ok := registry.Implementation.Entries["build"]
	if !ok {
		return nil
	}
	path := filepath.Join(root, filepath.Dir(filepath.FromSlash(entry.Script)), "🔣️.json")
	raw, err := os.ReadFile(path)
	if err != nil {
		return nil
	}
	var policy struct {
		Version int          `json:"version"`
		Aliases []buildAlias `json:"aliases"`
	}
	if json.Unmarshal(raw, &policy) != nil || policy.Version != 1 {
		return nil
	}
	return policy.Aliases
}

// 🔗️BindRoot makes the build verbs come from the repository around dir instead of the working directory; test binaries whose working directory is a sandbox bind their origin.
func BindRoot(dir string) {
	verbsLock.Lock()
	defer verbsLock.Unlock()
	verbsRoot, verbsDone, verbsFound = dir, false, nil
	aliasesFound = nil
}

// 🏗️BuildVerbs answers the build verbs of the repository around the bound directory or the working directory, read once; it answers none outside a repository.
func BuildVerbs() []string {
	verbs, _ := buildRouting()
	return verbs
}

func buildRouting() ([]string, []buildAlias) {
	verbsLock.Lock()
	defer verbsLock.Unlock()
	if verbsDone {
		return verbsFound, aliasesFound
	}
	verbsDone = true
	start, depth := verbsRoot, MaximumRootDepth
	if start == "" {
		start = SelectedRoot()
		if start != "" {
			depth = 1
		}
	}
	if start == "" {
		var err error
		if start, err = StartDirectory(os.Getenv, os.Getwd); err != nil {
			return nil, nil
		}
	}
	root, err := resolveRoot(start, depth)
	if err != nil {
		return nil, nil
	}
	if registry, err := LoadRegistry(root); err == nil {
		verbsFound, _ = BuildVerbsAt(root, registry)
		aliasesFound = readBuildAliases(root, registry)
	}
	return verbsFound, aliasesFound
}

// 📜️ScriptExtensions mark an argument as a script that the runtime runs.
var ScriptExtensions = []string{".ts", ".mjs", ".js"}

// 🎚️ScriptOptions are the neutral options that may precede a script; the runtime maps them to its own flags.
var ScriptOptions = []string{"watch", "cwd"}

// 📍️DashboardArguments is the authored run target that `repo dashboard` expands to.
var DashboardArguments = []string{"run", "@semio-tech/repo-dashboard-rs:run", "--output=stream", "--"}

func contains(values []string, value string) bool {
	for _, candidate := range values {
		if candidate == value {
			return true
		}
	}
	return false
}

func isScript(argument string) bool {
	for _, extension := range ScriptExtensions {
		if strings.HasSuffix(argument, extension) {
			return true
		}
	}
	return false
}

func scriptIndex(argv []string) int {
	index := 0
	for index < len(argv) {
		switch {
		case argv[index] == "--watch":
			index++
		case argv[index] == "--cwd":
			index += 2
		case strings.HasPrefix(argv[index], "--cwd="):
			index++
		default:
			if isScript(argv[index]) {
				return index
			}
			return -1
		}
	}
	return -1
}

// 🎯️PlanRoute plans with the build verbs of the surrounding repository.
func PlanRoute(argv []string) Plan {
	verbs, aliases := buildRouting()
	return planRouteWithBuildAliases(verbs, aliases, argv)
}

func buildValueOption(flag string) bool {
	switch flag {
	case "--language", "--workers", "--graph-policy", "--tool":
		return true
	}
	return false
}

func buildOperationIndex(args []string) int {
	for i := 0; i < len(args); i++ {
		flag, _, valued := strings.Cut(args[i], "=")
		switch {
		case buildValueOption(flag):
			if !valued {
				i++
			}
		case flag == "--service":
			if !valued {
				return i
			}
		default:
			return i
		}
	}
	return -1
}

func hasPathOperands(args []string) bool {
	operandsOnly, path := false, false
	for i := 0; i < len(args); i++ {
		word := args[i]
		if !operandsOnly {
			flag, _, valued := strings.Cut(word, "=")
			switch {
			case word == "--":
				operandsOnly = true
				continue
			case word == "--json", word == "--bail", word == "--local", word == "--remote-only":
				continue
			case buildValueOption(flag):
				if !valued {
					i++
					if i == len(args) { return false }
				}
				continue
			}
		}
		if word == "" || (!operandsOnly && strings.HasPrefix(word, "-")) || strings.Contains(word, "://") { return false }
		path = path || strings.ContainsAny(word, "/\\.")
	}
	return path || operandsOnly
}

func selectBuildAlias(aliases []buildAlias, args []string) []string {
	index := buildOperationIndex(args)
	if index < 0 {
		return nil
	}
	options := args[index+1:]
	for position, option := range options {
		if option == "--" {
			options = options[:position]
			break
		}
	}
	for _, alias := range aliases {
		if alias.Command != args[index] {
			continue
		}
		if !slices.ContainsFunc(alias.LauncherAnyOf, func(flag string) bool { return contains(options, flag) }) && !(alias.LauncherPathOperands && hasPathOperands(args[index+1:])) {
			continue
		}
		result := append(append([]string{}, args[:index]...), alias.Operation)
		for _, option := range alias.Insert {
			if !contains(options, option) {
				result = append(result, option)
			}
		}
		return append(result, args[index+1:]...)
	}
	return nil
}

// 🎯️PlanRouteWith selects the process route before domain flag parsing, using the supplied build verbs.
func PlanRouteWith(verbs []string, argv []string) Plan {
	return planRouteWithBuildAliases(verbs, nil, argv)
}

func planRouteWithBuildAliases(verbs []string, aliases []buildAlias, argv []string) Plan {
	arguments := append([]string{}, argv...)
	if len(argv) >= 4 && argv[0] == "dev" && argv[1] == "mcp" && argv[2] == "stdio" && argv[3] == "os" {
		return Plan{"workspace", arguments}
	}
	prefix := 0
	for prefix < len(argv) {
		if argv[prefix] == "--repo" && prefix+1 < len(argv) {
			prefix += 2
		} else if strings.HasPrefix(argv[prefix], "--repo=") {
			prefix++
		} else {
			break
		}
	}
	if prefix > 0 && prefix < len(argv) && argv[prefix] == "mcp" {
		return Plan{"mcp", append(append([]string{}, argv[:prefix]...), argv[prefix+1:]...)}
	}
	if len(argv) > 0 && argv[0] == "mcp" {
		return Plan{"mcp", arguments[1:]}
	}
	if len(argv) > 0 && argv[0] == "dashboard" {
		return Plan{"build", append(append([]string{}, DashboardArguments...), argv[1:]...)}
	}
	if len(argv) == 0 || argv[0] == "--help" || argv[0] == "-h" {
		return Plan{"build", arguments}
	}
	if scriptIndex(argv) >= 0 {
		return Plan{"script", arguments}
	}
	if alias := selectBuildAlias(aliases, argv); alias != nil {
		return Plan{"build", alias}
	}
	index := 0
	for index < len(argv) {
		if argv[index] == "--tool" {
			index += 2
			continue
		}
		if strings.HasPrefix(argv[index], "--tool=") {
			index++
			continue
		}
		if strings.HasPrefix(argv[index], "--service=") {
			index++
			continue
		}
		break
	}
	operation := buildOperationIndex(argv)
	if index > 0 || (index < len(argv) && contains(verbs, argv[index])) || (operation > 0 && (contains(verbs, argv[operation]) || contains([]string{"--help", "-h", "--version", "-V"}, argv[operation]))) {
		return Plan{"build", arguments}
	}
	return Plan{"domain", arguments}
}

// 🧩️LaunchArguments builds the runtime's argument vector: executable, its fixed leading arguments, the mapped script options, the script, the entry prefix and the caller's arguments.
func LaunchArguments(executable string, rt Runtime, flags []string, script string, prefix, args []string) []string {
	argv := append(append([]string{executable}, rt.Launch.Before...), flags...)
	argv = append(argv, script)
	argv = append(argv, prefix...)
	return append(argv, args...)
}

// 🎚️ScriptArguments maps the neutral leading options of a script route to the runtime's flags and splits the script from its arguments.
func ScriptArguments(rt Runtime, args []string) (flags []string, script string, rest []string, ok bool) {
	index := scriptIndex(args)
	if index < 0 {
		return nil, "", nil, false
	}
	for position := 0; position < index; position++ {
		name, value := strings.TrimPrefix(args[position], "--"), ""
		if before, after, found := strings.Cut(name, "="); found {
			name, value = before, after
		} else if name == "cwd" {
			position++
			value = args[position]
		}
		for _, flag := range rt.Launch.Options[name] {
			flags = append(flags, strings.ReplaceAll(flag, "{value}", value))
		}
	}
	return flags, args[index], args[index+1:], true
}

// 🛤️WithRuntimeOnPath prepends directories to the PATH entry of an environment list and applies fixed variables.
func WithRuntimeOnPath(environ []string, directories []string, fixed map[string]string) []string {
	key := "PATH"
	for _, entry := range environ {
		if name, _, found := strings.Cut(entry, "="); found && strings.EqualFold(name, "PATH") && runtime.GOOS == "windows" {
			key = name
		}
	}
	joined := strings.Join(directories, string(os.PathListSeparator))
	out := make([]string, 0, len(environ)+len(fixed)+1)
	seen := false
	for _, entry := range environ {
		name, value, found := strings.Cut(entry, "=")
		if found && name == key {
			seen = true
			if value != "" {
				entry = key + "=" + joined + string(os.PathListSeparator) + value
			} else {
				entry = key + "=" + joined
			}
		}
		if _, overridden := fixed[name]; found && overridden {
			continue
		}
		out = append(out, entry)
	}
	if !seen {
		out = append(out, key+"="+joined)
	}
	for name, value := range fixed {
		out = append(out, name+"="+value)
	}
	return out
}

// 🔁️RunChild starts the runtime as a child that shares the console, forwards interrupts and settles with its exit code; a non-zero exit code is returned as ExitError. Windows hands over this way (the runtime ends with the launcher through a job object), and a caller that continues after the runtime finished (the help of the full command) selects it as its HandOff.
func RunChild(executable string, argv []string, env []string) error {
	command := exec.Command(executable, argv[1:]...)
	stdout, stderr, closeLog := RunOutputWriters(env, os.Getpid(), os.Stdout, os.Stderr)
	defer closeLog()
	command.Stdin, command.Stdout, command.Stderr = os.Stdin, stdout, stderr
	command.Env = env
	hideChild(command, true)
	interrupts := make(chan os.Signal, 2)
	signal.Notify(interrupts, os.Interrupt)
	defer signal.Stop(interrupts)
	if err := command.Start(); err != nil {
		return err
	}
	release := containChild(command.Process.Pid)
	defer release()
	done := make(chan struct{})
	defer close(done)
	go func() {
		for {
			select {
			case received := <-interrupts:
				_ = command.Process.Signal(received)
			case <-done:
				return
			}
		}
	}()
	err := command.Wait()
	var exited *exec.ExitError
	if errors.As(err, &exited) {
		code := exited.ExitCode()
		if code < 0 {
			code = 130
		}
		return ExitError{Code: code}
	}
	return err
}

// 🏠️Host holds every effect the launcher uses to start an issued command.
type Host struct {
	Env     Environment
	Environ func() []string
	Stdout  func(text string)
	Stderr  func(text string)
	Getwd   func() (string, error)
	System  func(OsLocale) []string
	Target  func() (platform, arch string, musl bool)
	HandOff func(executable string, argv []string, env []string) error
	Provide func(ProvisionRequest) ProvisionRequest
	Self    func() string
	Prepare func(ctx context.Context, root string) error
}

// 🏠️DefaultHost wires the host to the real process.
func DefaultHost() Host {
	host := Host{
		Env:     os.Getenv,
		Environ: os.Environ,
		Stdout:  func(text string) { _, _ = os.Stdout.WriteString(text + "\n") },
		Stderr:  func(text string) { _, _ = os.Stderr.WriteString(text + "\n") },
		Getwd:   os.Getwd,
		System:  systemLanguages,
		Target:  HostTarget,
		HandOff: handOff,
		Self:    func() string { path, _ := os.Executable(); return path },
		Prepare: prepareWorkspacePackageLinks,
	}
	return host
}

// 🗣️speaker chooses the language lazily so that the silent hot path never reads the language protocol.
type speaker struct {
	host     Host
	root     string
	registry *Registry
	args     []string
	language string
	refused  bool
}

func (s *speaker) choose() bool {
	if s.language != "" {
		return true
	}
	if s.refused {
		return false
	}
	protocol, err := LoadLanguageProtocol(s.root, s.registry)
	if err != nil {
		s.refused = true
		s.host.Stderr(builtin(Builtin["languageProtocol"], map[string]string{"path": s.registry.Language.Protocol}))
		return false
	}
	resolution, refusal := protocol.ResolveLanguage(s.registry.Languages, s.args, s.host.Env, s.host.System)
	if refusal != nil {
		s.refused = true
		s.host.Stderr(protocol.Refuse(s.registry.Languages, refusal))
		return false
	}
	s.language = resolution.Language
	return true
}

func (s *speaker) text(id string, values map[string]string) string {
	return s.registry.Say(s.language, id, values)
}

func (s *speaker) fail(err error) int {
	var failure Failure
	if asFailure(err, &failure) {
		if failure.ID == "cancelled" {
			if s.choose() {
				s.host.Stderr(s.text("cancelled", nil))
			}
			return 130
		}
		if s.choose() {
			s.host.Stderr(s.text(failure.ID, failure.Values))
		}
		return 2
	}
	if s.choose() {
		s.host.Stderr(s.text("unexpected", map[string]string{"reason": err.Error()}))
	}
	return 1
}

// 🚀️Execute starts the entry named by the plan kind (build, workspace) or a script through the registry runtime; it returns only on failure, on Windows after the child exited, or in tests.
func (h Host) Execute(ctx context.Context, root, kind string, args []string) (code int) {
	if kind == "build" {
		for _, word := range args {
			if word == "--" {
				break
			}
			if word == "--service" || strings.HasPrefix(word, "--service=") {
				h.Stderr("Unknown build option --service. / Unbekannte Build-Option --service.")
				return 2
			}
		}
	}
	registry, err := LoadRegistry(root)
	if err != nil {
		return h.ReportRegistry(err)
	}
	talk := &speaker{host: h, root: root, registry: registry, args: args}
	if kind == "script" && h.namesVersionOfBuildEntry(root, registry, args) {
		return h.Version(args)
	}
	var entry Entry
	script, prefix, rest, flags := "", []string(nil), args, []string(nil)
	if kind != "script" {
		found, ok := registry.Implementation.Entries[kind]
		if !ok {
			return talk.failWith("entryUnknown", map[string]string{"name": kind, "declared": strings.Join(sortedKeys(registry.Implementation.Entries), ", ")})
		}
		entry, script, prefix = found, filepath.Join(root, filepath.FromSlash(found.Script)), found.Prefix
		if !isPlainFile(script) {
			return talk.failWith("entryMissing", map[string]string{"path": script})
		}
	}
	var run *RunStart
	if kind == "build" && RecordableBuildArguments(h.Env, args) {
		if started, err := StartRun(h.Env, root, "repo "+strings.Join(args, " "), os.Getpid(), time.Now, RunRandom, h.Env(runTicketEnvironment)); err == nil {
			run = &started
			h.Stderr(started.Line)
			defer func() { _ = FinishRun(started.Directory, code, time.Now) }()
		}
	}
	name, rt, err := registry.Pick(entry, h.Env)
	if err != nil {
		var unknown UnknownError
		asUnknown(err, &unknown)
		return talk.failWith("runtimeUnknown", map[string]string{"name": unknown.Name, "declared": strings.Join(unknown.Declared, ", ")})
	}
	if kind == "script" {
		var ok bool
		if flags, script, rest, ok = ScriptArguments(rt, args); !ok {
			return talk.failWith("entryMissing", map[string]string{"path": strings.Join(args, " ")})
		}
	}
	platform, arch, musl := h.Target()
	request := ProvisionRequest{Root: root, Name: name, Registry: registry, Runtime: rt, Platform: platform, Arch: arch, Musl: musl, Env: h.Env, Progress: func(id string, values map[string]string) {
		if talk.choose() {
			h.Stderr(talk.text(id, values))
		}
	}}
	if h.Provide != nil {
		request = h.Provide(request)
	}
	if _, present, locateFailure := request.Locate(); !present && (locateFailure != nil || !talk.choose()) {
		if locateFailure != nil {
			return talk.fail(locateFailure)
		}
		return 2
	}
	install, err := request.Ensure(ctx)
	if err != nil {
		return talk.fail(err)
	}
	if h.Prepare != nil {
		if err := h.Prepare(ctx, root); err != nil {
			if errors.Is(err, context.Canceled) {
				return talk.fail(Failure{ID: "cancelled"})
			}
			var failure Failure
			foreign := asFailure(err, &failure) && failure.ID == "namespaceForeignState"
			if asFailure(err, &failure) && !foreign {
				return talk.fail(err)
			}
			values := map[string]string{"reason": err.Error(), "command": RepairCommand}
			operation, free, boot := "", false, FleetEntry{}
			if kind == "build" {
				operation, free = NamedOperation(OperationsWithoutDependencies(root, registry), args)
			}
			if kind == "script" && !foreign {
				if declared, err := LoadFleetEntry(root, registry.Languages); err == nil && declared.Holds(platform, h.Env, script) {
					boot, free = declared, true
				}
			}
			if !free {
				if foreign {
					return talk.fail(err)
				}
				return talk.failWith("namespaceUnusable", values)
			}
			if talk.choose() {
				if boot.Name != nil {
					operation = boot.Name[talk.language]
				}
				values["operation"] = operation
				if foreign {
					h.Stderr(talk.text(failure.ID, failure.Values))
				} else {
					h.Stderr(talk.text("namespaceBypassed", values))
				}
			}
		}
	}
	argv := LaunchArguments(install.Executable, rt, flags, script, prefix, rest)
	directories := []string{install.Directory}
	if self := h.Self(); self != "" && filepath.Dir(self) != install.Directory {
		directories = append(directories, filepath.Dir(self))
	}
	if err := h.HandOff(install.Executable, argv, withRun(WithRuntimeOnPath(h.Environ(), directories, rt.Launch.Environment), run)); err != nil {
		var exited ExitError
		if asExit(err, &exited) {
			return exited.Code
		}
		return talk.failWith("handOffFailed", map[string]string{"path": install.Executable, "reason": err.Error()})
	}
	return 0
}

// 🔖️namesVersionOfBuildEntry tells whether a script route starts the build entry itself with its prefix and a version flag (`bun repo --version` runs `repo <entry script> repo --version`): the launcher answers it, like `repo --version`, instead of the entry, which has no version operation.
func (h Host) namesVersionOfBuildEntry(root string, registry *Registry, args []string) bool {
	index := scriptIndex(args)
	entry, found := registry.Implementation.Entries["build"]
	if index < 0 || !found || len(args) < index+3 || len(entry.Prefix) != 1 || args[index+1] != entry.Prefix[0] || (args[index+2] != "--version" && args[index+2] != "-V") {
		return false
	}
	start := root
	if cwd, err := h.Getwd(); err == nil {
		start = cwd
	}
	script := args[index]
	if !filepath.IsAbs(script) {
		script = filepath.Join(start, script)
	}
	return filepath.Clean(script) == filepath.Join(root, filepath.FromSlash(entry.Script))
}

func (s *speaker) failWith(id string, values map[string]string) int {
	return s.fail(Failure{ID: id, Values: values})
}

// #endregion 🏗️Entry

// 📜️withRun hands the opened run to the child: it closes the run itself when it replaces this process, so the record then ends with the real exit code.
func withRun(environ []string, run *RunStart) []string {
	if run == nil {
		return environ
	}
	return append(environ, runEnvironmentID+"="+run.ID, runEnvironmentDirectory+"="+run.Directory)
}
