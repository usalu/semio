// #region 🧲️Header

// 2026 Ueli Saluz <ueli@semio-tech.com>

// 🗣️language-contract proves language resolution against the shared fixture of the TypeScript resolver, and the bilingual completeness of every refusal.

// #endregion 🧲️Header

package adapter

import (
	"encoding/json"
	"fmt"
	"os"
	"path/filepath"
	"regexp"
	"strings"

	launcher "github.com/usalu/semio/repo/launcher"
	host "semio.tech/repo/test"
)

const languageFixture = "🧰️framework/🔨️modules/⚙️runtime/🗣️language/🧪️tests/🔣️.json"

type languageVectors struct {
	Languages []string
	Resolve   []struct {
		Name        string
		Args        []string
		Environment map[string]string
		Os          []string
		Expected    *struct{ Language, Source string }
		Refusal     string
	}
	Tags    [][2]string
	Neutral []string
}

// 📖️load reads the shared vectors and the protocol the launcher binds to its registry.
func load(ctx *host.Context) (languageVectors, *launcher.Registry, launcher.LanguageProtocol, error) {
	var vectors languageVectors
	var protocol launcher.LanguageProtocol
	raw, err := os.ReadFile(filepath.Join(ctx.RepoRoot, filepath.FromSlash(languageFixture)))
	if err != nil {
		return vectors, nil, protocol, err
	}
	if err = json.Unmarshal(raw, &vectors); err != nil {
		return vectors, nil, protocol, err
	}
	registry, err := launcher.LoadRegistry(ctx.RepoRoot)
	if err != nil {
		return vectors, nil, protocol, err
	}
	protocol, err = launcher.LoadLanguageProtocol(ctx.RepoRoot, registry)
	return vectors, registry, protocol, err
}

func resolveRows(ctx *host.Context) (host.Outcome, error) {
	vectors, _, protocol, err := load(ctx)
	if err != nil {
		return host.Outcome{}, err
	}
	rows := make([]map[string]any, 0, len(vectors.Resolve))
	for _, row := range vectors.Resolve {
		environment := row.Environment
		got, refusal := protocol.ResolveLanguage(vectors.Languages, row.Args, func(name string) string { return environment[name] }, func(launcher.OsLocale) []string { return row.Os })
		if refusal != nil {
			rows = append(rows, map[string]any{"name": row.Name, "choice": map[string]any{"refusal": refusal.Kind}})
			continue
		}
		rows = append(rows, map[string]any{"name": row.Name, "choice": map[string]any{"language": got.Language, "source": got.Source}})
	}
	return host.Outcome{Projection: map[string]any{"rows": rows}}, nil
}

func refusalTexts(ctx *host.Context) (host.Outcome, error) {
	vectors, registry, protocol, err := load(ctx)
	if err != nil {
		return host.Outcome{}, err
	}
	wanted := map[string][2]string{
		"none":     {"--language=en|de", "--language=en|de"},
		"flag":     {"Unknown language", "Unbekannte Sprache"},
		"variable": {"SEMIO_LANGUAGE names a language that is not offered", "nennt eine nicht angebotene Sprache"},
	}
	refused := make([]map[string]any, 0)
	for _, row := range vectors.Resolve {
		if row.Expected != nil {
			continue
		}
		environment := row.Environment
		_, refusal := protocol.ResolveLanguage(vectors.Languages, row.Args, func(name string) string { return environment[name] }, func(launcher.OsLocale) []string { return row.Os })
		if refusal == nil {
			return host.Outcome{}, fmt.Errorf("%s: expected a refusal", row.Name)
		}
		text := strings.Split(protocol.Refuse(registry.Languages, refusal), "\n")
		if len(text) != len(registry.Languages) {
			return host.Outcome{}, fmt.Errorf("%s: one line per language, got %d", row.Name, len(text))
		}
		want := wanted[row.Refusal]
		if !strings.Contains(text[0], want[0]) || !strings.Contains(text[1], want[1]) {
			return host.Outcome{}, fmt.Errorf("%s: %q", row.Name, text)
		}
		refused = append(refused, map[string]any{"name": row.Name, "kind": row.Refusal, "lines": len(text)})
	}
	return host.Outcome{Projection: map[string]any{"refusals": refused}}, nil
}

func subtags(ctx *host.Context) (host.Outcome, error) {
	vectors, _, protocol, err := load(ctx)
	if err != nil {
		return host.Outcome{}, err
	}
	tags := make([]map[string]any, 0, len(vectors.Tags))
	for _, pair := range vectors.Tags {
		got := protocol.LanguageSubtag(pair[0])
		if got != pair[1] {
			return host.Outcome{}, fmt.Errorf("%s: %s", pair[0], got)
		}
		tags = append(tags, map[string]any{"value": pair[0], "language": got})
	}
	neutral := make([]map[string]any, 0, len(vectors.Neutral))
	for _, value := range vectors.Neutral {
		if got := protocol.LanguageSubtag(value); got != "" {
			return host.Outcome{}, fmt.Errorf("%q must be neutral, got %q", value, got)
		}
		neutral = append(neutral, map[string]any{"value": value, "language": ""})
	}
	return host.Outcome{Projection: map[string]any{"tags": tags, "neutral": neutral}}, nil
}

func flagReader(ctx *host.Context) (host.Outcome, error) {
	_, _, protocol, err := load(ctx)
	if err != nil {
		return host.Outcome{}, err
	}
	if value, given := protocol.LanguageFlag([]string{"a", "--language", "de", "--", "--language=en"}); !given || value != "de" {
		return host.Outcome{}, fmt.Errorf("separator: %q", value)
	}
	if value, _ := protocol.LanguageFlag([]string{"--language=en", "--language=de"}); value != "de" {
		return host.Outcome{}, fmt.Errorf("last value: %q", value)
	}
	if _, given := protocol.LanguageFlag(nil); given {
		return host.Outcome{}, fmt.Errorf("no flag was given")
	}
	return host.Outcome{Projection: map[string]any{"stopsAtSeparator": "de", "keepsLastValue": "de", "absent": true}}, nil
}

func systemPattern(ctx *host.Context) (host.Outcome, error) {
	_, _, protocol, err := load(ctx)
	if err != nil {
		return host.Outcome{}, err
	}
	pattern, err := regexp.Compile(protocol.OsLocale.Darwin.Pattern)
	if err != nil {
		return host.Outcome{}, err
	}
	tags := []string{}
	for _, match := range pattern.FindAllStringSubmatch("(\n    \"en-US\",\n    \"de-CH\",\n    \"zh-Hans-CN\"\n)", -1) {
		tags = append(tags, match[1])
	}
	if strings.Join(tags, " ") != "en-US de-CH zh-Hans-CN" {
		return host.Outcome{}, fmt.Errorf("%q", tags)
	}
	return host.Outcome{Projection: map[string]any{"tags": tags}}, nil
}

// 🌉️Adapter is the registration entry point the generated host calls.
func Adapter() *host.Adapter {
	return host.NewAdapter("go").
		Subject("rows-resolve-or-refuse-as-the-reference-does", resolveRows).
		Subject("refusal-names-every-way-to-choose-in-every-language", refusalTexts).
		Subject("subtags-agree-with-the-reference", subtags).
		Subject("flag-reader-stops-at-the-separator", flagReader).
		Subject("system-pattern-parses-the-macos-output", systemPattern)
}
