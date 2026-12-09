// #region 🧲️Header

// 2026 Ueli Saluz <ueli@semio-tech.com>

// 🧭️workspace-root resolves the repository root from a start directory: the nearest ancestor whose package.json declares workspaces next to a 📋️project.json.

// #endregion 🧲️Header

package launcher

import (
	"crypto/sha256"
	"encoding/hex"
	"encoding/json"
	"errors"
	"fmt"
	"os"
	"path/filepath"
	"runtime"
	"strings"
	"unicode/utf16"
)

// #region 🧭️Root

// 🔢️MaximumRootDepth bounds the upward search, as the TypeScript and shell resolvers do.
const MaximumRootDepth = 32

// 🧱️RootMarkers are the file names that pair up at a repository root.
var RootMarkers = [2]string{"📋️project.json", "package.json"}

// 🚫️RootNotFoundError reports that no ancestor carries the paired markers.
type RootNotFoundError struct{ Start string }

// 🔤️Error names the start directory.
func (e RootNotFoundError) Error() string { return "workspace root not found from " + e.Start }

// ⚠️RootInvalidError reports a candidate root whose package.json is unreadable or malformed (Kind).
type RootInvalidError struct{ File, Kind string }

// 🔤️Error names the file and the reason.
func (e RootInvalidError) Error() string { return e.File + ": " + e.Kind }

// 📍️StartDirectory picks where the search begins: SEMIO_WORKSPACE_ROOT, then REPO_ROOT, then the working directory.
func StartDirectory(env Environment, getwd func() (string, error)) (string, error) {
	for _, name := range []string{"SEMIO_WORKSPACE_ROOT", "REPO_ROOT"} {
		if value := strings.TrimSpace(env(name)); value != "" {
			return filepath.Abs(value)
		}
	}
	return getwd()
}

var invocationRoot string

// 📍️SelectedRoot returns the explicit repository selected during process startup.
func SelectedRoot() string { return invocationRoot }

// 🧭️invocationPrefixWidth reads one leading `--repo` or `--language` option and tells whether it selects the repository.
func invocationPrefixWidth(args []string) (repository bool, width int) {
	if len(args) == 0 {
		return false, 0
	}
	switch first := args[0]; {
	case (first == "--repo" || first == "--language") && len(args) >= 2:
		return first == "--repo", 2
	case strings.HasPrefix(first, "--repo="):
		return true, 1
	case strings.HasPrefix(first, "--language="):
		return false, 1
	}
	return false, 0
}

// 🧭️orderInvocationRootPrefix places the repository selector first and keeps the language prefix and the command tail, as the native entrypoint does (shared fixture `repo-prefix.json`).
func orderInvocationRootPrefix(args []string) ([]string, error) {
	index, selectedAt, selectedWidth, selected := 0, 0, 0, false
	for {
		repository, width := invocationPrefixWidth(args[index:])
		if width == 0 {
			break
		}
		if repository {
			if selected {
				return nil, errors.New("--repo specified twice / --repo zweimal angegeben")
			}
			selected, selectedAt, selectedWidth = true, index, width
		}
		index += width
	}
	if !selected || selectedAt == 0 {
		return args, nil
	}
	ordered := append([]string{}, args...)
	copy(ordered, args[selectedAt:selectedAt+selectedWidth])
	copy(ordered[selectedWidth:], args[:selectedAt])
	return ordered, nil
}

// 📌️InvocationRootPrefix splits the leading `--repo` selector from the command tail and refuses a missing, dashed or repeated selector in both languages.
func InvocationRootPrefix(args []string) (string, []string, error) {
	args, err := orderInvocationRootPrefix(args)
	if err != nil {
		return "", nil, err
	}
	if len(args) == 0 {
		return "", args, nil
	}
	value, inline := strings.CutPrefix(args[0], "--repo=")
	rest := args[1:]
	if !inline {
		if args[0] != "--repo" {
			return "", args, nil
		}
		if len(rest) > 0 {
			value, rest = rest[0], rest[1:]
		}
	}
	if value == "" || strings.HasPrefix(value, "-") {
		return "", nil, errors.New("--repo requires a directory / --repo benötigt ein Verzeichnis")
	}
	if len(rest) > 0 && (rest[0] == "--repo" || strings.HasPrefix(rest[0], "--repo=")) {
		return "", nil, errors.New("--repo specified twice / --repo zweimal angegeben")
	}
	return value, rest, nil
}

func validateInvocationRoot(selected string) (string, error) {
	path := selected
	if !filepath.IsAbs(path) {
		cwd, err := os.Getwd()
		if err != nil {
			return "", err
		}
		path = strings.TrimRight(cwd, string(os.PathSeparator)) + string(os.PathSeparator) + selected
	}
	if !withinPathBudget(path, 256) {
		return "", errors.New("Repository path exceeds 256 units / Repository-Pfad überschreitet 256 Einheiten")
	}
	path, err := filepath.EvalSymlinks(path)
	if err != nil {
		return "", fmt.Errorf("Repository directory unavailable / Repository-Verzeichnis nicht verfügbar: %w", err)
	}
	path = canonicalRoot(path)
	facts, err := os.Stat(path)
	if err != nil || !facts.IsDir() || !withinPathBudget(path, 256) {
		return "", errors.New("Bounded repository directory required / Begrenztes Repository-Verzeichnis erforderlich")
	}
	return path, nil
}

func isPlainFile(path string) bool {
	info, err := os.Lstat(path)
	return err == nil && info.Mode().IsRegular()
}

func declaresWorkspaces(file string) (bool, error) {
	raw, err := os.ReadFile(file)
	if err != nil {
		return false, RootInvalidError{File: file, Kind: "unreadable"}
	}
	var document struct {
		Workspaces json.RawMessage `json:"workspaces"`
	}
	if err := json.Unmarshal(raw, &document); err != nil {
		return false, RootInvalidError{File: file, Kind: "malformed"}
	}
	text := strings.TrimSpace(string(document.Workspaces))
	return strings.HasPrefix(text, "[") || strings.HasPrefix(text, "{"), nil
}

// 🔍️ResolveRoot walks upwards from start and answers the first directory with paired markers and a workspaces declaration.
func ResolveRoot(start string) (string, error) {
	return resolveRoot(start, MaximumRootDepth)
}

func resolveRoot(start string, maximumDepth int) (string, error) {
	directory, err := filepath.Abs(start)
	if err != nil {
		return "", err
	}
	for depth := 0; depth < maximumDepth; depth++ {
		if isPlainFile(filepath.Join(directory, RootMarkers[0])) && isPlainFile(filepath.Join(directory, RootMarkers[1])) {
			declared, err := declaresWorkspaces(filepath.Join(directory, RootMarkers[1]))
			if err != nil {
				return "", err
			}
			if declared {
				return directory, nil
			}
		}
		parent := filepath.Dir(directory)
		if parent == directory {
			break
		}
		directory = parent
	}
	return "", RootNotFoundError{Start: start}
}

// 🪟️FinalPathSpelling turns a Windows final path into the name a shell uses, exactly as libuv's `realpath` does: `\\?\UNC\server\share` becomes `\\server\share`, `\\?\C:\x` becomes `C:\x`, anything else stays. See https://learn.microsoft.com/windows/win32/fileio/naming-a-file#win32-file-namespaces
func FinalPathSpelling(final string) string {
	if rest, found := strings.CutPrefix(final, `\\?\UNC\`); found {
		return `\\` + rest
	}
	return strings.TrimPrefix(final, `\\?\`)
}

// 🧱️IsRootNotFound reports whether err is a missing root.
func IsRootNotFound(err error) bool {
	var missing RootNotFoundError
	return errors.As(err, &missing)
}

// #endregion 🧭️Root

// #region 🏠️MachineState

const machineStateEnvironment = "SEMIO_MACHINE_STATE_DIRECTORY"

const machineStateMaximumCharacters = 120

type machineStateMove struct {
	prefix string
	to     []string
}

var machineStateMoved = []machineStateMove{{".cache", nil}, {".nx", []string{"nx"}}}

func withinPathBudget(path string, maximum int) bool {
	for _, character := range path {
		maximum -= utf16.RuneLen(character)
		if maximum < 0 {
			return false
		}
	}
	return true
}

// 🗂️machineStateDirectory answers the declared state directory, or "" when none is declared: a relative, empty or overlong declaration is no declaration.
func machineStateDirectory(env Environment) string {
	named := env(machineStateEnvironment)
	if named == "" || !filepath.IsAbs(named) || !withinPathBudget(named, machineStateMaximumCharacters) || strings.ContainsRune(named, 0) {
		return ""
	}
	return filepath.Clean(named)
}

var machineStateProtectedHomeFolders = []string{"Documents", "Desktop", "Downloads", "Library/Mobile Documents", "Library/CloudStorage"}

// 🛡️machineStateProtected tells whether root lies in a folder macOS privacy protection guards (home Documents, Desktop, Downloads, iCloud Drive, cloud storage, or /Volumes), where disk image volumes cannot execute programs; case-insensitive, whole segments, macOS only. Mirrors `machineStateProtectedV1` of the TypeScript machine-state module (fixture `🧪️tests/🧫️fixtures/protection.json`).
func machineStateProtected(goos, home, root string) bool {
	if goos != "darwin" {
		return false
	}
	inside := func(folder string) bool {
		base := strings.ToLower(strings.TrimRight(filepath.ToSlash(filepath.Clean(folder)), "/"))
		target := strings.ToLower(filepath.ToSlash(filepath.Clean(root)))
		return target == base || strings.HasPrefix(target, base+"/")
	}
	if inside("/Volumes") {
		return true
	}
	for _, folder := range machineStateProtectedHomeFolders {
		if inside(filepath.Join(home, folder)) {
			return true
		}
	}
	return false
}

// 🏠️defaultMachineStateDirectory is `<home>/Library/Caches/semio/state/<sha256(canonical root)[:8]>` for a checkout in a protected folder, else "": the checkout keeps its own `.cache`. Same value as `machineStateDefaultDirectoryV1`.
func defaultMachineStateDirectory(goos, home, root string) string {
	canonical := filepath.Clean(root)
	if !machineStateProtected(goos, home, canonical) {
		return ""
	}
	sum := sha256.Sum256([]byte(canonical))
	return filepath.Join(home, "Library", "Caches", "semio", "state", hex.EncodeToString(sum[:])[:8])
}

// 🪵️machineStateProvisioned tells whether the checkout already holds provisioned state of its own (`<root>/.cache/b`, a real directory): such a machine keeps it. Mirrors `machineStateProvisionedV1` (schema `Protection.provisioned`).
func machineStateProvisioned(root string) bool {
	info, err := os.Lstat(filepath.Join(root, ".cache", "b"))
	return err == nil && info.IsDir()
}

// 🧭️MachinePath is `filepath.Join(root, segments...)` with the machine state moved; without a declaration it is exactly that join.
func MachinePath(env Environment, root string, segments ...string) string {
	directory := machineStateDirectory(env)
	if directory == "" && !machineStateProvisioned(root) {
		if home, err := os.UserHomeDir(); err == nil {
			directory = defaultMachineStateDirectory(runtime.GOOS, home, root)
		}
	}
	if directory == "" {
		return filepath.Join(append([]string{root}, segments...)...)
	}
	parts := strings.Split(filepath.Join(append([]string{"."}, segments...)...), string(filepath.Separator))
	for _, move := range machineStateMoved {
		if move.prefix == parts[0] {
			return filepath.Join(append(append([]string{directory}, move.to...), parts[1:]...)...)
		}
	}
	return filepath.Join(append([]string{root}, segments...)...)
}

// #endregion 🏠️MachineState
