// #region 🧲️Header

// 2026 Ueli Saluz <ueli@semio-tech.com>

// 🧭️root-contract proves workspace root resolution against the neutral corpus that the TypeScript, shell and PowerShell resolvers share.

// #endregion 🧲️Header

package adapter

import (
	"encoding/json"
	"fmt"
	"os"
	"path/filepath"
	"strings"

	launcher "github.com/usalu/semio/repo/launcher"
	host "semio.tech/repo/test"
)

const (
	corpusFile       = "🧰️framework/🔨️modules/🏃️process/🧭️routing/🏠️workspace/🧪️tests/🧫️fixtures/🔣️.json"
	repoPrefixVector = "🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧪️tests/🧫️fixtures/🚪️entrypoint/repo-prefix.json"
)

type corpusRow struct {
	ID       string
	Files    map[string]string
	Start    string
	Expected *string
}

// 📖️read decodes one repository-relative JSON document into the given value.
func read(ctx *host.Context, relative string, into any) error {
	raw, err := os.ReadFile(filepath.Join(ctx.RepoRoot, filepath.FromSlash(relative)))
	if err != nil {
		return err
	}
	return json.Unmarshal(raw, into)
}

// 🧱️materialize writes one corpus row below the work directory and answers the start directory; a row without a root sits below the maximum depth.
func materialize(ctx *host.Context, index int, row corpusRow) (base, start string, err error) {
	base = filepath.Join(ctx.WorkDir, fmt.Sprint(index))
	if row.Expected == nil {
		base = filepath.Join(append([]string{base}, strings.Split(strings.Repeat("a/", launcher.MaximumRootDepth), "/")[:launcher.MaximumRootDepth]...)...)
	}
	for name, content := range row.Files {
		path := filepath.Join(base, filepath.FromSlash(name))
		if err = os.MkdirAll(filepath.Dir(path), 0o755); err != nil {
			return
		}
		if err = os.WriteFile(path, []byte(content), 0o644); err != nil {
			return
		}
	}
	start = filepath.Join(base, filepath.FromSlash(row.Start))
	err = os.MkdirAll(start, 0o755)
	return
}

func readCorpus(ctx *host.Context) ([]corpusRow, error) {
	var corpus struct{ Cases []corpusRow }
	return corpus.Cases, read(ctx, corpusFile, &corpus)
}

func corpusRoots(ctx *host.Context) (host.Outcome, error) {
	rows, err := readCorpus(ctx)
	if err != nil {
		return host.Outcome{}, err
	}
	roots := make([]map[string]any, 0, len(rows))
	for index, row := range rows {
		base, start, err := materialize(ctx, index, row)
		if err != nil {
			return host.Outcome{}, err
		}
		got, resolveErr := launcher.ResolveRoot(start)
		if resolveErr != nil {
			roots = append(roots, map[string]any{"id": row.ID, "root": nil})
			continue
		}
		realBase, _ := filepath.EvalSymlinks(base)
		realRoot, _ := filepath.EvalSymlinks(got)
		relative, err := filepath.Rel(realBase, realRoot)
		if err != nil {
			return host.Outcome{}, err
		}
		roots = append(roots, map[string]any{"id": row.ID, "root": filepath.ToSlash(relative)})
	}
	return host.Outcome{Projection: map[string]any{"roots": roots}}, nil
}

func malformedRefused(ctx *host.Context) (host.Outcome, error) {
	rows, err := readCorpus(ctx)
	if err != nil {
		return host.Outcome{}, err
	}
	refusals := make([]map[string]any, 0)
	for index, row := range rows {
		if !strings.HasPrefix(row.ID, "malformed") {
			continue
		}
		_, start, err := materialize(ctx, index, row)
		if err != nil {
			return host.Outcome{}, err
		}
		_, resolveErr := launcher.ResolveRoot(start)
		if resolveErr == nil || launcher.IsRootNotFound(resolveErr) {
			return host.Outcome{}, fmt.Errorf("%s: a malformed package.json must be refused, not skipped: %v", row.ID, resolveErr)
		}
		refusals = append(refusals, map[string]any{"id": row.ID, "refused": true})
	}
	if len(refusals) == 0 {
		return host.Outcome{}, fmt.Errorf("the corpus holds no malformed row")
	}
	return host.Outcome{Projection: map[string]any{"refusals": refusals}}, nil
}

func finalPathSpelling(ctx *host.Context) (host.Outcome, error) {
	var vectors struct {
		FinalPaths []struct{ Final, Spelling string }
	}
	raw, err := ctx.InputBytes("shared://🧭️root-contract/🔣️.json")
	if err != nil {
		return host.Outcome{}, err
	}
	if err := json.Unmarshal(raw, &vectors); err != nil {
		return host.Outcome{}, err
	}
	rows := make([]map[string]any, 0, len(vectors.FinalPaths))
	for _, row := range vectors.FinalPaths {
		got := launcher.FinalPathSpelling(row.Final)
		if got != row.Spelling {
			return host.Outcome{}, fmt.Errorf("%s: %s, want %s", row.Final, got, row.Spelling)
		}
		rows = append(rows, map[string]any{"final": row.Final, "spelling": got})
	}
	return host.Outcome{Projection: map[string]any{"spellings": rows}}, nil
}

func startDirectory(ctx *host.Context) (host.Outcome, error) {
	var vectors struct {
		Starts []struct {
			Name        string
			Environment map[string]string
			Cwd         string
			Want        string
		}
	}
	raw, err := ctx.InputBytes("shared://🧭️root-contract/🔣️.json")
	if err != nil {
		return host.Outcome{}, err
	}
	if err := json.Unmarshal(raw, &vectors); err != nil {
		return host.Outcome{}, err
	}
	rows := make([]map[string]any, 0, len(vectors.Starts))
	for _, row := range vectors.Starts {
		environment := row.Environment
		got, err := launcher.StartDirectory(func(name string) string { return environment[name] }, func() (string, error) { return row.Cwd, nil })
		slashed := filepath.ToSlash(got)
		if err != nil || slashed != row.Want && !strings.HasSuffix(slashed, row.Want) {
			return host.Outcome{}, fmt.Errorf("%s: %q %v", row.Name, got, err)
		}
		rows = append(rows, map[string]any{"name": row.Name, "start": row.Want})
	}
	return host.Outcome{Projection: map[string]any{"starts": rows}}, nil
}

func repositoryPrefix(ctx *host.Context) (host.Outcome, error) {
	var rows []struct {
		Args, Remaining []string
		Root            *string
		Error           string
	}
	if err := read(ctx, repoPrefixVector, &rows); err != nil {
		return host.Outcome{}, err
	}
	answers := make([]map[string]any, 0, len(rows))
	for _, row := range rows {
		root, remaining, err := launcher.InvocationRootPrefix(row.Args)
		if row.Error != "" {
			if err == nil || !strings.Contains(err.Error(), row.Error) {
				return host.Outcome{}, fmt.Errorf("%q: %v", row.Args, err)
			}
			answers = append(answers, map[string]any{"args": row.Args, "error": row.Error})
			continue
		}
		value := ""
		if row.Root != nil {
			value = *row.Root
		}
		if err != nil || root != value || strings.Join(remaining, "\x00") != strings.Join(row.Remaining, "\x00") {
			return host.Outcome{}, fmt.Errorf("%q: %q %q %v", row.Args, root, remaining, err)
		}
		answers = append(answers, map[string]any{"args": row.Args, "root": value, "remaining": remaining})
	}
	return host.Outcome{Projection: map[string]any{"prefixes": answers}}, nil
}

// 🌉️Adapter is the registration entry point the generated host calls.
func Adapter() *host.Adapter {
	return host.NewAdapter("go").
		Subject("corpus-resolves-the-nearest-root", corpusRoots).
		Subject("malformed-package-is-refused", malformedRefused).
		Subject("final-path-reads-as-the-shell-spelling", finalPathSpelling).
		Subject("environment-chooses-the-start-first", startDirectory).
		Subject("repository-prefix-preserves-every-operand", repositoryPrefix)
}
